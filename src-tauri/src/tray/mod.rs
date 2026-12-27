use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::commands::open_taskbar_settings;
use crate::state::{apply_audio_and_dsp, apply_preset_to_state, AudioState, PresetId, SharedState};

pub const TRAY_ID: &str = "voxboost-tray";
const DEBOUNCE_MS: u64 = 180;
static LAST_SHOW_MS: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn format_tooltip(state: &AudioState) -> String {
    if state.muted {
        "VoxBoost — Silenciado".to_string()
    } else if state.volume > 100 {
        let db = crate::dsp::calculate_preamp_db(state.volume);
        format!("VoxBoost — {}% (+{:.1} dB Boost)", state.volume, db)
    } else {
        format!("VoxBoost — {}%", state.volume)
    }
}

pub fn update_tray_tooltip(app: &AppHandle, state: &AudioState) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(format_tooltip(state)));
    }
}

pub fn position_flyout_window(window: &WebviewWindow) {
    let mut work_area = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work_area as *mut RECT as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };

    if ok.is_err() {
        return;
    }

    let scale = window.scale_factor().unwrap_or(1.0);
    let (win_w, win_h) = match window.outer_size() {
        Ok(size) => (size.width as i32, size.height as i32),
        Err(_) => ((320.0 * scale) as i32, (380.0 * scale) as i32),
    };

    let margin = (12.0 * scale) as i32;
    let x = (work_area.right - win_w - margin).max(work_area.left);
    let y = (work_area.bottom - win_h - margin).max(work_area.top);

    let _ = window.set_position(PhysicalPosition::new(x, y));
}

pub fn show_flyout(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        position_flyout_window(&window);
        LAST_SHOW_MS.store(now_ms(), Ordering::SeqCst);
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn toggle_flyout(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            show_flyout(app);
        }
    }
}

pub fn hide_flyout_if_debounced(window: &tauri::Window) {
    let elapsed = now_ms().saturating_sub(LAST_SHOW_MS.load(Ordering::SeqCst));
    if elapsed < DEBOUNCE_MS {
        return;
    }
    let _ = window.hide();
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let mute_item = MenuItem::with_id(app, "mute", "Silenciar / Activar sonido", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let preset_normal = MenuItem::with_id(app, "preset_normal", "Perfil: Normal", true, None::<&str>)?;
    let preset_cinema = MenuItem::with_id(app, "preset_cinema", "Perfil: Cine / Plex", true, None::<&str>)?;
    let preset_max = MenuItem::with_id(app, "preset_max_boost", "Perfil: Boost Máximo", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let taskbar_item = MenuItem::with_id(
        app,
        "taskbar_settings",
        "Ocultar icono nativo de Windows",
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &mute_item,
            &sep1,
            &preset_normal,
            &preset_cinema,
            &preset_max,
            &sep2,
            &taskbar_item,
            &quit_item,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("VoxBoost")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "mute" => {
                if let Some(shared) = app.try_state::<SharedState>() {
                    let updated = shared.0.lock().ok().map(|mut g| {
                        g.muted = !g.muted;
                        g.clone()
                    });
                    if let Some(state) = updated {
                        apply_audio_and_dsp(app, &state);
                    }
                }
            }
            "preset_normal" => apply_preset_from_tray(app, PresetId::Normal),
            "preset_cinema" => apply_preset_from_tray(app, PresetId::Cinema),
            "preset_max_boost" => apply_preset_from_tray(app, PresetId::MaxBoost),
            "taskbar_settings" => {
                let _ = open_taskbar_settings();
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_flyout(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

fn apply_preset_from_tray(app: &AppHandle, preset: PresetId) {
    if let Some(shared) = app.try_state::<SharedState>() {
        let updated = shared.0.lock().ok().map(|mut g| {
            apply_preset_to_state(&mut g, preset);
            g.clone()
        });
        if let Some(state) = updated {
            apply_audio_and_dsp(app, &state);
        }
    }
}
