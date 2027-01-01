//! Orbo on the Car Thing itself. It only draws and listens; the PC does the rest.

mod app;
mod pc;

use std::net::{Ipv4Addr, TcpListener};
use std::process::ExitCode;

use eframe::egui::ViewportBuilder;
use orbo_core::wire::PORT;

const USAGE: &str = "orbo-device          start Orbo on the Car Thing\n\
    orbo-device --fps    also print the frame rate every 5 seconds";

fn run(show_fps: bool) -> Result<(), String> {
    // The Car Thing's only network is the USB cable. Anywhere else, stay on this computer.
    let address = if cfg!(target_os = "linux") { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST };
    let listener = TcpListener::bind((address, PORT))
        .map_err(|e| format!("Orbo could not use port {PORT}. Is it already running? {e}"))?;
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Orbo on the Car Thing")
            .with_app_id("orbo")
            .with_inner_size(orbo_screen::SIZE)
            .with_fullscreen(cfg!(target_os = "linux")),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let start = move |cc: &eframe::CreationContext<'_>| {
        let ctx = cc.egui_ctx.clone();
        ctx.set_fonts(orbo_screen::fonts(vec![]));
        let pc = pc::Pc::wait(listener, move || ctx.request_repaint());
        Ok(Box::new(app::App::new(cc, pc, show_fps)?) as Box<dyn eframe::App>)
    };
    eframe::run_native("orbo", options, Box::new(start)).map_err(|e| format!("Orbo could not start: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => run(false),
        ["--fps"] => run(true),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
