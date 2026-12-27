pub mod audio;
pub mod dsp;
pub mod state;
pub mod tray;

mod commands;

use std::sync::Mutex;

use tauri::{Emitter, Manager};

use crate::state::{app_data_dir, load_state, save_state, sync_dsp_file_only, SharedState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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

            sync_dsp_file_only(&handle, &initial_state);
            save_state(&data_dir, &initial_state);
            app.manage(SharedState(Mutex::new(initial_state)));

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
                    save_state(&app_data_dir(&listener_handle), &state);
                    let _ = listener_handle.emit("audio-state-changed", state);
                }
            });

            Ok(())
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
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación VoxBoost");
}
