use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{HSTRING, PCWSTR};

use crate::dsp::{self, ApoStatus};
use crate::state::{
    app_data_dir, apply_audio_and_dsp, apply_preset_to_state, voxboost_dsp_file_path, AudioState,
    PresetId, SharedState,
};
use crate::updater::{self, SharedUpdateState, UpdateInfo};
use crate::watcher;

fn open_shell_uri(uri: &str) -> Result<(), String> {
    let verb = HSTRING::from("open");
    let target = HSTRING::from(uri);
    let ret = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if (ret.0 as isize) <= 32 {
        Err(format!("No se pudo abrir '{uri}'"))
    } else {
        Ok(())
    }
}

#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn get_audio_state(shared: State<'_, SharedState>) -> AudioState {
    shared.0.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn set_volume(
    app: AppHandle,
    shared: State<'_, SharedState>,
    volume: u16,
) -> Result<AudioState, String> {
    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.volume = volume.min(300);
        if guard.volume > 0 && guard.muted {
            guard.muted = false;
        }
        guard.clone()
    };
    apply_audio_and_dsp(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn set_mute(
    app: AppHandle,
    shared: State<'_, SharedState>,
    muted: bool,
) -> Result<AudioState, String> {
    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.muted = muted;
        guard.clone()
    };
    apply_audio_and_dsp(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn set_voice_clarity(
    app: AppHandle,
    shared: State<'_, SharedState>,
    enabled: bool,
) -> Result<AudioState, String> {
    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.voice_clarity = enabled;
        guard.clone()
    };
    apply_audio_and_dsp(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn set_limiter(
    app: AppHandle,
    shared: State<'_, SharedState>,
    enabled: bool,
) -> Result<AudioState, String> {
    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.limiter_enabled = enabled;
        guard.clone()
    };
    apply_audio_and_dsp(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn apply_preset(
    app: AppHandle,
    shared: State<'_, SharedState>,
    preset: PresetId,
) -> Result<AudioState, String> {
    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        apply_preset_to_state(&mut guard, preset);
        guard.clone()
    };
    apply_audio_and_dsp(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn get_apo_status(app: AppHandle) -> ApoStatus {
    let dsp_file = voxboost_dsp_file_path(&app_data_dir(&app));
    dsp::detect_apo_status(&dsp_file)
}

#[tauri::command]
pub fn setup_apo_include(app: AppHandle) -> Result<ApoStatus, String> {
    let dsp_file = voxboost_dsp_file_path(&app_data_dir(&app));
    if let Some(shared) = app.try_state::<SharedState>() {
        if let Ok(guard) = shared.0.lock() {
            crate::state::sync_dsp_file_only(&app, &guard);
        }
    }
    dsp::ensure_voxboost_included(&dsp_file).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_taskbar_settings() -> Result<(), String> {
    open_shell_uri("ms-settings:taskbar")
}

#[tauri::command]
pub fn open_apo_download() -> Result<(), String> {
    open_shell_uri("https://sourceforge.net/projects/equalizerapo/files/latest/download")
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(
    app: AppHandle,
    shared: State<'_, SharedState>,
    enabled: bool,
) -> Result<AudioState, String> {
    let autolaunch = app.autolaunch();
    if enabled {
        autolaunch.enable().map_err(|e| e.to_string())?;
    } else {
        autolaunch.disable().map_err(|e| e.to_string())?;
    }

    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.autostart = enabled;
        guard.clone()
    };
    crate::state::save_state(&app_data_dir(&app), &updated);
    let _ = app.emit("audio-state-changed", updated.clone());
    Ok(updated)
}

#[tauri::command]
pub fn get_media_watcher() -> bool {
    watcher::is_media_watcher_enabled()
}

#[tauri::command]
pub fn set_media_watcher(
    app: AppHandle,
    shared: State<'_, SharedState>,
    enabled: bool,
) -> Result<AudioState, String> {
    watcher::set_media_watcher_enabled(enabled)?;

    let updated = {
        let mut guard = shared.0.lock().map_err(|_| "Estado bloqueado".to_string())?;
        guard.media_watcher = enabled;
        guard.clone()
    };
    crate::state::save_state(&app_data_dir(&app), &updated);
    let _ = app.emit("audio-state-changed", updated.clone());
    Ok(updated)
}

#[tauri::command]
pub fn get_available_update(shared_update: State<'_, SharedUpdateState>) -> Option<UpdateInfo> {
    shared_update.0.lock().ok().and_then(|g| g.clone())
}

#[tauri::command]
pub fn dismiss_update(shared_update: State<'_, SharedUpdateState>) {
    if let Ok(mut guard) = shared_update.0.lock() {
        *guard = None;
    }
}

#[tauri::command]
pub fn install_update(
    app: AppHandle,
    shared_update: State<'_, SharedUpdateState>,
) -> Result<(), String> {
    let info = shared_update
        .0
        .lock()
        .map_err(|_| "Estado de actualización bloqueado".to_string())?
        .clone()
        .ok_or_else(|| "No hay actualizaciones disponibles".to_string())?;

    let launched_installer = updater::download_and_launch_installer(&info)?;
    if launched_installer {
        app.exit(0);
    }
    Ok(())
}
