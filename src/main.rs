// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use slint::{PhysicalPosition, PhysicalSize, Timer, TimerMode};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
use chrono::Local;
use std::time::Duration;
use std::os::windows::process::CommandExt;
use std::process::Command;

slint::include_modules!();
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) } as u32;
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) } as u32;
    let update_clock = {
        let ui_weak = ui.as_weak();
        move || {
            if let Some(ui) = ui_weak.upgrade(){
                let now = Local::now().format("%-I:%M %p").to_string();
                ui.set_clock_text(now.into());
            }
        }
    };
    update_clock();
    let clock_timer = Timer::default();
    
    ui.on_quit_mbir(|| {
        let _ = slint::quit_event_loop();
    });

    ui.on_shutdown_computer(|| {
        let _ = Command::new("shutdown")
            .args(["/s", "/t", "0"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    });

    ui.on_restart_computer(|| {
        let _ = Command::new("shutdown")
            .args(["/r", "/t", "0"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    });

    clock_timer.start(TimerMode::Repeated, Duration::from_secs(1), update_clock);
    ui.window().set_position(PhysicalPosition::new(0, 0));
    ui.window().set_size(PhysicalSize::new(screen_w, screen_h));

    ui.run()?;

    Ok(())
}