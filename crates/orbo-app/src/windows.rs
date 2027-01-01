//! Everything that talks to Windows: volume, programs, the current song and PC readings.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::os::windows::process::CommandExt as _;
use std::process::Command as Process;
use std::ptr::null;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orbo_core::backend::{
    Backend, Live, MASTER, Media, Program, Reading, Result, Volume, friendly_name, keep_order,
};
use sysinfo::System;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume,
    MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
use windows::core::{HSTRING, Interface as _, PWSTR, w};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Windows counts time in 100 ns ticks from 1601. This is 1970 on that scale.
const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
const TICKS_PER_SECOND: f64 = 10_000_000.0;

type WinResult<T> = windows::core::Result<T>;
type Shared<T> = Arc<Mutex<T>>;

fn read<T: Clone>(shared: &Shared<T>) -> T {
    shared.lock().unwrap_or_else(|e| e.into_inner()).deref().clone()
}

fn write<T>(shared: &Shared<T>, value: T) {
    *shared.lock().unwrap_or_else(|e| e.into_inner()) = value;
}

pub fn tell(message: &str) {
    unsafe {
        MessageBoxW(None, &HSTRING::from(message), w!("Orbo"), MB_OK | MB_ICONINFORMATION);
    }
}

/// Windows' own fonts, for letters the bundled ones lack.
pub fn extra_fonts() -> Vec<Vec<u8>> {
    let folder = std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), std::path::PathBuf::from);
    ["segoeui.ttf", "YuGothM.ttc", "malgun.ttf", "msyh.ttc"]
        .iter()
        .filter_map(|name| std::fs::read(folder.join("Fonts").join(name)).ok())
        .collect()
}

pub struct Windows {
    order: Vec<String>,
    media: Shared<Option<Media>>,
    readings: Shared<Vec<Reading>>,
    toggle: Sender<()>,
}

impl Windows {
    pub fn new() -> Self {
        // An error here comes back from the first audio call, with a message on screen.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let (toggle, toggles) = channel();
        let (media, readings) = (Shared::default(), Shared::default());
        let (media_out, readings_out) = (media.clone(), readings.clone());
        std::thread::spawn(move || watch_media(&toggles, &media_out));
        std::thread::spawn(move || watch_readings(&readings_out));
        Self { order: vec![], media, readings, toggle }
    }

    fn volumes(&mut self) -> WinResult<(Vec<Volume>, bool)> {
        let speakers = speakers()?;
        let master: IAudioEndpointVolume = unsafe { speakers.Activate(CLSCTX_ALL, None)? };
        let (level, muted) = unsafe { (master.GetMasterVolumeLevelScalar()?, master.GetMute()?.as_bool()) };
        let apps = sessions(&speakers)?;
        self.order = keep_order(&self.order, &apps.keys().cloned().collect::<BTreeSet<_>>());

        let whole_pc = Volume { id: MASTER.to_owned(), name: "Everything".to_owned(), level: percent(level) };
        let each_app = self.order.iter().filter_map(|exe| {
            let level = unsafe { apps.get(exe)?.first()?.GetMasterVolume() }.ok()?;
            Some(Volume { id: exe.clone(), name: friendly_name(exe), level: percent(level) })
        });
        Ok((std::iter::once(whole_pc).chain(each_app).collect(), muted))
    }

    fn change_volume(id: &str, level: u8) -> WinResult<()> {
        let speakers = speakers()?;
        let level = f32::from(level) / 100.0;
        if id == MASTER {
            let master: IAudioEndpointVolume = unsafe { speakers.Activate(CLSCTX_ALL, None)? };
            return unsafe { master.SetMasterVolumeLevelScalar(level, null()) };
        }
        for volume in sessions(&speakers)?.get(id).into_iter().flatten() {
            unsafe { volume.SetMasterVolume(level, null())? };
        }
        Ok(())
    }

    fn change_mute(on: bool) -> WinResult<()> {
        let master: IAudioEndpointVolume = unsafe { speakers()?.Activate(CLSCTX_ALL, None)? };
        unsafe { master.SetMute(on, null()) }
    }
}

impl Backend for Windows {
    fn live(&mut self) -> (Live, Option<String>) {
        let (volumes, muted, problem) = match self.volumes() {
            Ok((volumes, muted)) => (volumes, muted, None),
            Err(e) => {
                let message =
                    format!("Volume is not available. Check that Windows has a sound device. ({e})");
                (vec![], false, Some(message))
            }
        };
        let live = Live { volumes, muted, media: read(&self.media), readings: read(&self.readings) };
        (live, problem)
    }

    fn set_volume(&mut self, id: &str, level: u8) -> Result<()> {
        Self::change_volume(id, level).map_err(|e| format!("Windows did not change the volume: {e}"))
    }

    fn set_mute(&mut self, on: bool) -> Result<()> {
        Self::change_mute(on).map_err(|e| format!("Windows did not change mute: {e}"))
    }

    fn play_pause(&mut self) -> Result<()> {
        self.toggle.send(()).map_err(|_| "Music control is not available on this PC.".to_owned())
    }
}

fn percent(level: f32) -> u8 {
    (level.clamp(0.0, 1.0) * 100.0).round() as u8
}

fn speakers() -> WinResult<IMMDevice> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eConsole)
    }
}

/// The volume controls of every program playing sound. One program can have several.
fn sessions(speakers: &IMMDevice) -> WinResult<BTreeMap<String, Vec<ISimpleAudioVolume>>> {
    let manager: IAudioSessionManager2 = unsafe { speakers.Activate(CLSCTX_ALL, None)? };
    let list = unsafe { manager.GetSessionEnumerator()? };
    let count = unsafe { list.GetCount()? };
    let mut found = BTreeMap::<String, Vec<ISimpleAudioVolume>>::new();
    for i in 0..count {
        // A program can close while we look at it, so one that fails is left out.
        let session = || -> WinResult<(String, ISimpleAudioVolume)> {
            let control = unsafe { list.GetSession(i)? };
            let id = unsafe { control.cast::<IAudioSessionControl2>()?.GetProcessId()? };
            Ok((program_file(id)?, control.cast()?))
        };
        if let Ok((exe, volume)) = session() {
            found.entry(exe).or_default().push(volume);
        }
    }
    Ok(found)
}

fn program_file(process_id: u32) -> WinResult<String> {
    let mut path = [0_u16; 1024];
    let mut length = path.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)?;
        let named =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        CloseHandle(process)?;
        named?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    Ok(path.rsplit('\\').next().unwrap_or(&path).to_lowercase())
}

fn song(session: &Session) -> WinResult<Media> {
    let about = session.TryGetMediaPropertiesAsync()?.join()?;
    let timeline = session.GetTimelineProperties()?;
    let playing = session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
    let duration = timeline.EndTime()?.duration as f64 / TICKS_PER_SECOND;
    let reported = timeline.Position()?.duration as f64 / TICKS_PER_SECOND;
    // Players only report now and then, so add the time since.
    let since = if playing {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        let updated =
            (timeline.LastUpdatedTime()?.universal_time - UNIX_EPOCH_TICKS) as f64 / TICKS_PER_SECOND;
        (now - updated).max(0.0)
    } else {
        0.0
    };
    let title = about.Title()?.to_string_lossy();
    Ok(Media {
        title: if title.is_empty() { "Unknown".to_owned() } else { title },
        artist: about.Artist()?.to_string_lossy(),
        playing,
        position: (reported + since).min(duration) as u32,
        duration: duration as u32,
    })
}

fn watch_media(toggles: &Receiver<()>, media: &Shared<Option<Media>>) {
    let Ok(manager) = SessionManager::RequestAsync().and_then(|request| request.join()) else {
        return;
    };
    loop {
        let session = manager.GetCurrentSession().ok();
        write(media, session.as_ref().and_then(|s| song(s).ok()));
        match toggles.recv_timeout(Duration::from_secs(1)) {
            Ok(()) => {
                let toggled = session.map(|s| s.TryTogglePlayPauseAsync().and_then(|request| request.join()));
                if matches!(toggled, Some(Ok(true))) {
                    std::thread::sleep(Duration::from_millis(150));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn graphics_card() -> Option<(u8, u8)> {
    let output = Process::new("nvidia-smi")
        .args(["--query-gpu=utilization.gpu,temperature.gpu", "--format=csv,noheader,nounits"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let (load, temperature) = text.lines().next()?.split_once(',')?;
    Some((load.trim().parse().ok()?, temperature.trim().parse().ok()?))
}

fn watch_readings(readings: &Shared<Vec<Reading>>) {
    let Ok(mut system) = System::new() else { return };
    system.refresh_cpu_usage();
    let mut has_card = true;
    loop {
        std::thread::sleep(Duration::from_secs(2));
        system.refresh_cpu_usage();
        system.refresh_memory();
        let reading = |name: &str, percent: u8, unit, is_temperature| Reading {
            name: name.to_owned(),
            text: format!("{percent}{unit}"),
            percent,
            is_temperature,
        };
        let cpu = system.global_cpu_usage().round() as u8;
        let memory =
            (system.used_memory() as f64 / system.total_memory().max(1) as f64 * 100.0).round() as u8;
        let card = if has_card { graphics_card() } else { None };
        has_card = card.is_some();
        let card = card.into_iter().flat_map(|(load, temperature)| {
            [reading("GPU", load, "%", false), reading("GPU temp", temperature, "\u{b0}", true)]
        });
        let all = std::iter::once(reading("CPU", cpu, "%", false))
            .chain(card)
            .chain([reading("Memory", memory, "%", false)])
            .collect();
        write(readings, all);
    }
}

/// Every program in the Start menu, desktop and Store alike.
pub fn list_programs() -> Result<Vec<Program>> {
    const SCRIPT: &str = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
        ConvertTo-Json -Compress @(Get-StartApps | Select-Object Name,AppID)";
    let failed = |why: String| format!("Could not read your Start menu: {why}");
    let output = Process::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| failed(e.to_string()))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).trim().to_owned()));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let parsed = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}').trim());
    let list = parsed.map_err(|e| failed(e.to_string()))?;
    // Some PowerShell versions wrap the list in an object.
    let mut programs: Vec<Program> = list
        .as_array()
        .or_else(|| list["value"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|app| {
            let (id, name) = (app["AppID"].as_str()?, app["Name"].as_str()?);
            let is_web_link = ["http:", "https:"].iter().any(|p| id.to_lowercase().starts_with(p));
            (!id.is_empty() && !name.is_empty() && !is_web_link)
                .then(|| Program { id: id.to_owned(), name: name.to_owned() })
        })
        .collect();
    programs.sort_by_key(|p| p.name.to_lowercase());
    Ok(programs)
}

/// The caller has already checked that the Start menu lists this ID.
pub fn open_program(id: &str) -> Result<()> {
    Process::new("explorer.exe")
        .arg(format!("shell:AppsFolder\\{id}"))
        .spawn()
        .map(drop)
        .map_err(|e| format!("Windows could not open that program: {e}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Reads a real PC and changes nothing. CI runs it with `--ignored` on Windows.
    #[test]
    #[ignore = "needs a real Windows PC"]
    fn reads_this_pc() {
        let programs = list_programs().unwrap();
        println!("{} programs, first {:?}", programs.len(), programs.first());
        assert!(!programs.is_empty());

        let mut pc = Windows::new();
        std::thread::sleep(Duration::from_secs(4));
        let (live, problem) = pc.live();
        println!("{live:?}\nproblem: {problem:?}");
        assert_eq!(live.readings.first().unwrap().name, "CPU");
        assert_eq!(live.readings.last().unwrap().name, "Memory");
        assert!(live.readings.last().unwrap().percent > 0);
        assert_eq!(live.volumes.is_empty(), problem.is_some());
    }
}
