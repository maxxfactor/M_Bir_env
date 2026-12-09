#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod webview;

#[cfg(target_os = "windows")]
mod gl_bindings {
    #![allow(unsafe_op_in_unsafe_fn)]
    include!(concat!(env!("OUT_DIR"), "/gl_bindings.rs"));
}

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use chrono::{Datelike, Local};
use slint::{PhysicalPosition, PhysicalSize, Timer, TimerMode};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

use crate::webview::WebView;

slint::include_modules!();
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn main() -> Result<(), Box<dyn Error>> {
    setup_slint_with_wgpu();
    let ui = AppWindow::new()?;

    // Store WGPU handles on RenderingSetup so Servo only initializes when the browser is opened
    let wgpu_handles: Rc<RefCell<Option<(slint::wgpu_30::wgpu::Device, slint::wgpu_30::wgpu::Queue)>>> =
        Rc::new(RefCell::new(None));
    let webview_created = Rc::new(Cell::new(false));

    let wgpu_handles_setup = wgpu_handles.clone();
    ui.window()
        .set_rendering_notifier(move |state, graphics_api| {
            if matches!(state, slint::RenderingState::RenderingSetup)
                && wgpu_handles_setup.borrow().is_none()
            {
                let slint::GraphicsAPI::WGPU30 { device, queue, .. } = graphics_api else {
                    panic!("Slint did not select a wgpu-30 renderer");
                };
                *wgpu_handles_setup.borrow_mut() = Some((device.clone(), queue.clone()));
            }
        })
        .expect("Failed to install rendering notifier");

    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) } as u32;
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) } as u32;

    let update_clock = {
        let ui_weak = ui.as_weak();
        let wgpu_handles = wgpu_handles.clone();
        let webview_created = webview_created.clone();
        move || {
            if let Some(ui) = ui_weak.upgrade() {
                let now = Local::now();
                ui.set_date_text(format_date_with_ordinal(&now).into());
                ui.set_clock_text(now.format("%-I:%M %p").to_string().into());

                if ui.get_web_browser_open() && !webview_created.get() {
                    if let Some((device, queue)) = wgpu_handles.borrow().as_ref() {
                        WebView::new(
                            ui.clone_strong(),
                            "https://slint.dev".into(),
                            device.clone(),
                            queue.clone(),
                        );
                        webview_created.set(true);
                    }
                }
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

fn setup_slint_with_wgpu() {
    use slint::wgpu_30::{WGPUConfiguration, WGPUSettings};

    let mut wgpu_settings = WGPUSettings::default();

    #[cfg(target_os = "windows")]
    {
        // Must be DX12 on Windows to support texture sharing from ANGLE's D3D11 via NT handles.
        wgpu_settings.backends = slint::wgpu_30::wgpu::Backends::DX12;
    }

    slint::BackendSelector::new()
        .require_wgpu_30(WGPUConfiguration::Automatic(wgpu_settings))
        .select()
        .expect("Failed to create Slint backend with WGPU based renderer");
}

fn format_date_with_ordinal(now: &chrono::DateTime<Local>) -> String {
    let day = now.day();
    let suffix = match day % 100 {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{} {day}{suffix} {}", now.format("%a %b"), now.year())
}