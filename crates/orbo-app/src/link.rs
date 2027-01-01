//! Keeps the PC's slow work off the screen's thread.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use orbo_core::backend::{Backend, Command, Live, Program, Result, check_launch, coalesce};

const POLL: Duration = Duration::from_secs(1);
const LIST_LASTS: Duration = Duration::from_secs(60);

/// How to list programs and open one by its ID.
#[derive(Clone, Copy)]
pub struct Launcher {
    pub list: fn() -> Result<Vec<Program>>,
    pub open: fn(&str) -> Result<()>,
}

#[derive(Default)]
pub struct News {
    /// Fresh readings, taken once by the screen.
    pub live: Option<Live>,
    /// Something the PC can't read right now.
    pub problem: Option<String>,
    /// Why the last command didn't work, taken once by the screen.
    pub failed: Option<String>,
    pub programs: Option<Result<Vec<Program>>>,
}

pub struct Link {
    commands: Sender<Command>,
    launches: Sender<(String, Vec<Program>)>,
    news: Arc<Mutex<News>>,
}

fn open(news: &Mutex<News>) -> MutexGuard<'_, News> {
    news.lock().unwrap_or_else(|e| e.into_inner())
}

fn apply(backend: &mut impl Backend, command: &Command) -> Result<()> {
    match command {
        Command::SetVolume { id, level } => backend.set_volume(id, *level),
        Command::SetMute(on) => backend.set_mute(*on),
        Command::PlayPause => backend.play_pause(),
        Command::Launch(_) => Ok(()),
    }
}

fn run_backend(mut backend: impl Backend, commands: &Receiver<Command>, news: &Mutex<News>, wake: &dyn Fn()) {
    loop {
        let (live, problem) = backend.live();
        {
            let mut news = open(news);
            news.live = Some(live);
            news.problem = problem;
        }
        wake();
        let next_poll = Instant::now() + POLL;
        loop {
            let first = match commands.recv_timeout(next_poll.saturating_duration_since(Instant::now())) {
                Ok(command) => command,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            let all = coalesce(std::iter::once(first).chain(commands.try_iter()).collect());
            for command in &all {
                if let Err(message) = apply(&mut backend, command) {
                    open(news).failed = Some(message);
                    wake();
                }
            }
        }
    }
}

fn run_launcher(
    launcher: Launcher,
    launches: &Receiver<(String, Vec<Program>)>,
    news: &Mutex<News>,
    wake: &dyn Fn(),
) {
    let mut installed = (launcher.list)();
    let mut listed_at = Instant::now();
    open(news).programs = Some(installed.clone());
    wake();
    while let Ok((id, chosen)) = launches.recv() {
        if installed.is_err() || listed_at.elapsed() > LIST_LASTS {
            installed = (launcher.list)();
            listed_at = Instant::now();
            open(news).programs = Some(installed.clone());
        }
        let opened = installed
            .clone()
            .and_then(|installed| check_launch(&id, &chosen, &installed))
            .and_then(|()| (launcher.open)(&id));
        open(news).failed = opened.err();
        wake();
    }
}

impl Link {
    /// `make_backend` runs on the worker thread, because Windows ties audio objects to one thread.
    pub fn start<B: Backend>(
        make_backend: impl FnOnce() -> B + Send + 'static,
        launcher: Launcher,
        wake: impl Fn() + Clone + Send + 'static,
    ) -> Self {
        let news = Arc::<Mutex<News>>::default();
        let (commands, command_queue) = channel();
        let (launches, launch_queue) = channel();
        let (backend_news, launcher_news) = (news.clone(), news.clone());
        let launcher_wake = wake.clone();
        std::thread::spawn(move || run_backend(make_backend(), &command_queue, &backend_news, &wake));
        std::thread::spawn(move || run_launcher(launcher, &launch_queue, &launcher_news, &launcher_wake));
        Self { commands, launches, news }
    }

    pub fn news(&self) -> MutexGuard<'_, News> {
        open(&self.news)
    }

    pub fn send(&self, command: Command, chosen: &[Program]) {
        let sent = match command {
            Command::Launch(id) => self.launches.send((id, chosen.to_vec())).is_ok(),
            other => self.commands.send(other).is_ok(),
        };
        if !sent {
            self.news().failed = Some("Orbo lost touch with the PC. Close it and start it again.".to_owned());
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use orbo_core::demo::{Demo, programs};

    use super::*;

    fn wait<T>(link: &Link, mut ready: impl FnMut(&mut News) -> Option<T>) -> T {
        let give_up = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(found) = ready(&mut link.news()) {
                return found;
            }
            assert!(Instant::now() < give_up, "nothing arrived");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn start() -> Link {
        let launcher = Launcher { list: || Ok(programs()), open: |id| Err(format!("opened {id}")) };
        Link::start(|| Demo::new(|| 0.0), launcher, || {})
    }

    #[test]
    fn a_volume_change_comes_back_in_the_readings() {
        let link = start();
        link.send(Command::SetVolume { id: "spotify.exe".into(), level: 7 }, &[]);
        wait(&link, |n| n.live.take().filter(|l| l.volumes[2].level == 7));
    }

    #[test]
    fn only_launcher_programs_open() {
        let link = start();
        link.send(Command::Launch("demo.steam".into()), &[]);
        assert!(wait(&link, |n| n.failed.take()).contains("not in your launcher"));
        link.send(Command::Launch("demo.steam".into()), &programs());
        assert_eq!(wait(&link, |n| n.failed.take()), "opened demo.steam");
    }
}
