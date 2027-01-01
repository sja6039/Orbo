#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Orbo for the PC: the Car Thing preview, the planet editor and the PC controls.

mod app;
mod car_thing;
mod device;
mod editor;
mod link;
#[cfg(windows)]
mod windows;

use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{Local, Timelike as _};
use eframe::egui::{ViewportBuilder, vec2};
use orbo_core::demo::{Demo, programs};
use orbo_core::settings::default_path;
use orbo_core::wire::WallClock;

use crate::link::{Device, Launcher, Link};

const USAGE: &str = "Orbo runs your Windows PC from a Spotify Car Thing.\n\n\
    orbo          start Orbo\n\
    orbo --demo   use sample data, change nothing on this PC and save nothing";

fn tell(message: &str) {
    #[cfg(windows)]
    windows::tell(message);
    #[cfg(not(windows))]
    eprintln!("{message}");
}

fn wall_clock() -> WallClock {
    let now = Local::now();
    WallClock {
        hour: now.hour(),
        minute: now.minute(),
        short_date: now.format("%a, %b %-d").to_string(),
        long_date: now.format("%a, %B %-d").to_string(),
    }
}

fn demo_link(wake: impl Fn() + Clone + Send + 'static) -> Link {
    let clock = || {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.map_or(0.0, |d| d.as_secs_f64())
    };
    let launcher = Launcher { list: || Ok(programs()), open: |_| Ok(()) };
    let device = Device { find: car_thing::on_this_computer, clock: wall_clock };
    Link::start(move || Demo::new(clock), launcher, device, wake)
}

#[cfg(windows)]
fn real_link(wake: impl Fn() + Clone + Send + 'static) -> Link {
    let launcher = Launcher { list: windows::list_programs, open: windows::open_program };
    let device = Device { find: car_thing::on_usb, clock: wall_clock };
    Link::start(windows::Windows::new, launcher, device, wake)
}

#[cfg(not(windows))]
fn real_link(wake: impl Fn() + Clone + Send + 'static) -> Link {
    demo_link(wake)
}

fn extra_fonts() -> Vec<Vec<u8>> {
    #[cfg(windows)]
    return windows::extra_fonts();
    #[cfg(not(windows))]
    vec![]
}

/// Two copies would overwrite each other's settings. The lock goes away when Orbo closes.
fn only_copy(settings: &std::path::Path) -> Result<File, String> {
    let folder = settings.parent().ok_or("Orbo's settings folder is missing.")?;
    let lock = std::fs::create_dir_all(folder).and_then(|()| File::create(folder.join("orbo.lock")));
    let lock = lock.map_err(|e| format!("Orbo could not use {}: {e}", folder.display()))?;
    lock.try_lock().map_err(|_| "Orbo is already running.".to_owned())?;
    Ok(lock)
}

fn run(path: Option<PathBuf>) -> Result<(), String> {
    let _lock = path.as_deref().map(only_copy).transpose()?;
    let demo = path.is_none();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Orbo")
            .with_inner_size(vec2(1240.0, 740.0))
            .with_min_inner_size(vec2(860.0, 480.0)),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let start = move |cc: &eframe::CreationContext<'_>| {
        let ctx = cc.egui_ctx.clone();
        ctx.set_fonts(orbo_screen::fonts(extra_fonts()));
        let wake = move || ctx.request_repaint();
        let link = if demo { demo_link(wake) } else { real_link(wake) };
        let app = app::App::new(cc, link, path)?;
        Ok(Box::new(app) as Box<dyn eframe::App>)
    };
    eframe::run_native("Orbo", options, Box::new(start)).map_err(|e| format!("Orbo could not start: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--demo"] => run(None),
        [] if cfg!(windows) => default_path()
            .ok_or("Windows did not say where to keep settings.".into())
            .and_then(|p| run(Some(p))),
        [] => Err("Orbo controls Windows. On this computer, try: orbo --demo".to_owned()),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            tell(&message);
            ExitCode::FAILURE
        }
    }
}
