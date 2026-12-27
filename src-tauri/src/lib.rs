pub mod audio;
pub mod dsp;
pub mod state;
pub mod tray;
pub mod updater;
pub mod watcher;

mod commands;

use std::sync::Mutex;
use std::time::Duration;

use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use crate::state::{
    app_data_dir, load_state, save_state, sync_dsp_file_only, voxboost_dsp_file_path, SharedState,
};
use crate::updater::SharedUpdateState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let handle = app.handle().clone();
            let data_dir = app_data_dir(&handle);
            let mut initial_state = load_state(&data_dir);

            if initial_state.volume <= 100 {
                if let Ok(win_vol) = audio::get_master_volume() {
                    initial_state.volume = win_vol;
                }
            } else {
                let _ = audio::set_master_volume(100);
            }
            if let Ok(win_mute) = audio::get_mute() {
                initial_state.muted = win_mute;
            }
            if let Ok(auto_enabled) = app.autolaunch().is_enabled() {
                initial_state.autostart = auto_enabled;
            }
            initial_state.media_watcher = watcher::is_media_watcher_enabled();

            sync_dsp_file_only(&handle, &initial_state);
            save_state(&data_dir, &initial_state);
            let tooltip_state = initial_state.clone();
            app.manage(SharedState(Mutex::new(initial_state)));
            app.manage(SharedUpdateState(Mutex::new(None)));

            if let Err(err) = tray::setup_tray(&handle) {
                eprintln!("[VoxBoost] Error al iniciar System Tray: {err}");
            }
            tray::update_tray_tooltip(&handle, &tooltip_state);

            // Si Equalizer APO está instalado pero falta el enlace relativo correcto o sigue
            // el Preamp: -6 dB por defecto, intenta migrar/configurar automáticamente.
            let dsp_file = voxboost_dsp_file_path(&data_dir);
            let mut apo_status = dsp::detect_apo_status(&dsp_file);
            if apo_status.installed && !apo_status.voxboost_included {
                if let Ok(updated_status) = dsp::ensure_voxboost_included(&dsp_file) {
                    apo_status = updated_status;
                }
            }
            if !apo_status.installed || !apo_status.voxboost_included {
                tray::show_flyout(&handle);
            }

            let listener_handle = handle.clone();
            audio::start_volume_listener(move |new_vol, new_muted| {
                let updated = if let Some(shared) = listener_handle.try_state::<SharedState>() {
                    if let Ok(mut guard) = shared.0.lock() {
                        guard.muted = new_muted;
                        if new_vol < 100 || guard.volume <= 100 {
                            guard.volume = new_vol;
                        }
                        Some(guard.clone())
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Some(state) = updated {
                    sync_dsp_file_only(&listener_handle, &state);
                    tray::update_tray_tooltip(&listener_handle, &state);
                    save_state(&app_data_dir(&listener_handle), &state);
                    let _ = listener_handle.emit("audio-state-changed", state);
                }
            });

            // Comprobación opcional de actualizaciones en segundo plano (100% offline-safe).
            let update_handle = handle.clone();
            std::thread::Builder::new()
                .name("voxboost-update-check".to_string())
                .spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    if let Some(info) = updater::check_for_update() {
                        if let Some(shared) = update_handle.try_state::<SharedUpdateState>() {
                            if let Ok(mut guard) = shared.0.lock() {
                                *guard = Some(info.clone());
                            }
                        }
                        let _ = update_handle.emit("update-available", info);
                        tray::show_flyout(&update_handle);
                    }
                })
                .ok();

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(false) = event {
                tray::hide_flyout_if_debounced(window);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_version,
            commands::get_audio_state,
            commands::set_volume,
            commands::set_mute,
            commands::set_voice_clarity,
            commands::set_limiter,
            commands::apply_preset,
            commands::get_apo_status,
            commands::setup_apo_include,
            commands::open_taskbar_settings,
            commands::open_apo_download,
            commands::get_autostart,
            commands::set_autostart,
            commands::get_media_watcher,
            commands::set_media_watcher,
            commands::get_available_update,
            commands::dismiss_update,
            commands::install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación VoxBoost");
}
