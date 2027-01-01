//! Keeps the PC's slow work off the screen's thread, and the Car Thing up to date.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use orbo_core::backend::{Backend, Command, Live, Program, Result, check_launch, coalesce};
use orbo_core::settings::Settings;
use orbo_core::wire::{Update, WallClock};

use crate::car_thing;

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
    pub car_thing: bool,
}

/// How to find the Car Thing, and the time to show on it.
#[derive(Clone, Copy)]
pub struct Device {
    pub find: fn() -> std::io::Result<std::net::SocketAddr>,
    pub clock: fn() -> WallClock,
}

/// What the Car Thing needs to know.
#[derive(Default)]
struct Facts {
    settings: Settings,
    live: Live,
}

/// The queues of the two threads that change things on the PC.
#[derive(Clone)]
struct Queues {
    commands: Sender<Command>,
    launches: Sender<(String, Vec<Program>)>,
}

impl Queues {
    fn send(&self, command: Command, chosen: &[Program]) -> bool {
        match command {
            Command::Launch(id) => self.launches.send((id, chosen.to_vec())).is_ok(),
            other => self.commands.send(other).is_ok(),
        }
    }
}

pub struct Link {
    queues: Queues,
    news: Arc<Mutex<News>>,
    facts: Arc<Mutex<Facts>>,
    changes: Sender<()>,
}

fn open<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

fn apply(backend: &mut impl Backend, command: &Command) -> Result<()> {
    match command {
        Command::SetVolume { id, level } => backend.set_volume(id, *level),
        Command::SetMute(on) => backend.set_mute(*on),
        Command::PlayPause => backend.play_pause(),
        Command::Launch(_) => Ok(()),
    }
}

fn run_backend(
    mut backend: impl Backend,
    commands: &Receiver<Command>,
    news: &Mutex<News>,
    tell_car_thing: impl Fn(&Live),
    wake: &dyn Fn(),
) {
    loop {
        let (live, problem) = backend.live();
        tell_car_thing(&live);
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
        device: Device,
        wake: impl Fn() + Clone + Send + 'static,
    ) -> Self {
        let news = Arc::<Mutex<News>>::default();
        let (commands, command_queue) = channel();
        let (launches, launch_queue) = channel();
        let queues = Queues { commands, launches };
        let facts = Arc::<Mutex<Facts>>::default();
        let (changes, change_queue) = channel();

        let (backend_news, launcher_news, device_news) = (news.clone(), news.clone(), news.clone());
        let (launcher_wake, device_wake) = (wake.clone(), wake.clone());
        let (backend_facts, device_facts) = (facts.clone(), facts.clone());
        let (backend_changes, device_queues) = (changes.clone(), queues.clone());
        std::thread::spawn(move || {
            let tell_car_thing = move |live: &Live| {
                open(&backend_facts).live = live.clone();
                // Fails only when the Car Thing's thread has ended, which means Orbo is closing.
                let _ = backend_changes.send(());
            };
            run_backend(make_backend(), &command_queue, &backend_news, tell_car_thing, &wake);
        });
        std::thread::spawn(move || {
            let update = || {
                let Facts { settings, live } = &*open(&device_facts);
                Update { settings: settings.clone(), live: live.clone(), clock: (device.clock)() }
            };
            let on_command = |command| {
                let chosen = open(&device_facts).settings.apps.clone();
                device_queues.send(command, &chosen);
            };
            let on_connected = |yes| {
                open(&device_news).car_thing = yes;
                device_wake();
            };
            car_thing::run(device.find, update, &change_queue, on_command, on_connected);
        });
        std::thread::spawn(move || run_launcher(launcher, &launch_queue, &launcher_news, &launcher_wake));
        Self { queues, news, facts, changes }
    }

    /// Shows these settings on the Car Thing.
    pub fn share(&self, settings: &Settings) {
        open(&self.facts).settings = settings.clone();
        // Fails only when the Car Thing's thread has ended, which means Orbo is closing.
        let _ = self.changes.send(());
    }

    pub fn news(&self) -> MutexGuard<'_, News> {
        open(&self.news)
    }

    pub fn send(&self, command: Command, chosen: &[Program]) {
        if !self.queues.send(command, chosen) {
            self.news().failed = Some("Orbo lost touch with the PC. Close it and start it again.".to_owned());
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::{BufReader, Write as _};
    use std::net::TcpListener;
    use std::sync::OnceLock;

    use orbo_core::demo::{Demo, programs};
    use orbo_core::wire::{command_to_line, read_line};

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

    fn start(find: fn() -> std::io::Result<std::net::SocketAddr>) -> Link {
        let launcher = Launcher { list: || Ok(programs()), open: |id| Err(format!("opened {id}")) };
        Link::start(|| Demo::new(|| 0.0), launcher, Device { find, clock }, || {})
    }

    fn clock() -> WallClock {
        WallClock { hour: 9, minute: 41, short_date: String::new(), long_date: String::new() }
    }

    fn nowhere() -> std::io::Result<std::net::SocketAddr> {
        Err(std::io::ErrorKind::NotFound.into())
    }

    fn pretend_car_thing() -> &'static TcpListener {
        static LISTENER: OnceLock<TcpListener> = OnceLock::new();
        LISTENER.get_or_init(|| TcpListener::bind("127.0.0.1:0").unwrap())
    }

    #[test]
    fn the_car_thing_sees_and_changes_this_pc() {
        let link = start(|| pretend_car_thing().local_addr());
        for _ in 0..2 {
            let (mut stream, _) = pretend_car_thing().accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap());
            let mut next = || Update::from_line(&read_line(&mut lines).unwrap()).unwrap();
            assert_eq!(next().clock, clock());

            let seed = next().settings.look.planet.seed + 1;
            let mut settings = Settings::default();
            settings.look.planet.seed = seed;
            link.share(&settings);
            while next().settings != settings {}

            let level = next().live.volumes[0].level - 1;
            let command = Command::SetVolume { id: "master".into(), level };
            stream.write_all(command_to_line(&command).as_bytes()).unwrap();
            while next().live.volumes[0].level != level {}
            assert!(link.news().car_thing);

            stream.write_all(command_to_line(&Command::Launch("demo.steam".into())).as_bytes()).unwrap();
            assert!(wait(&link, |n| n.failed.take()).contains("not in your launcher"));
        }
    }

    #[test]
    fn a_volume_change_comes_back_in_the_readings() {
        let link = start(nowhere);
        link.send(Command::SetVolume { id: "spotify.exe".into(), level: 7 }, &[]);
        wait(&link, |n| n.live.take().filter(|l| l.volumes[2].level == 7));
    }

    #[test]
    fn only_launcher_programs_open() {
        let link = start(nowhere);
        link.send(Command::Launch("demo.steam".into()), &[]);
        assert!(wait(&link, |n| n.failed.take()).contains("not in your launcher"));
        link.send(Command::Launch("demo.steam".into()), &programs());
        assert_eq!(wait(&link, |n| n.failed.take()), "opened demo.steam");
    }
}
