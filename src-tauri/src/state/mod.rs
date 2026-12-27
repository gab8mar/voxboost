use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::audio;
use crate::dsp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetId {
    Normal,
    Cinema,
    MaxBoost,
}

impl Default for PresetId {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioState {
    pub volume: u16,
    pub muted: bool,
    pub voice_clarity: bool,
    pub limiter_enabled: bool,
    pub active_preset: PresetId,
    pub autostart: bool,
    #[serde(default)]
    pub media_watcher: bool,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            volume: 100,
            muted: false,
            voice_clarity: false,
            limiter_enabled: true,
            active_preset: PresetId::Normal,
            autostart: false,
            media_watcher: false,
        }
    }
}

pub struct SharedState(pub Mutex<AudioState>);

pub fn app_data_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn state_file_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("state.json")
}

pub fn voxboost_dsp_file_path(app_data_dir: &Path) -> PathBuf {
    dsp::resolve_voxboost_file_path(app_data_dir)
}

pub fn load_state(app_data_dir: &Path) -> AudioState {
    let path = state_file_path(app_data_dir);
    let mut state: AudioState = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    state.volume = state.volume.min(300);
    state
}

pub fn save_state(app_data_dir: &Path, state: &AudioState) {
    let path = state_file_path(app_data_dir);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn apply_preset_to_state(state: &mut AudioState, preset: PresetId) {
    state.active_preset = preset;
    match preset {
        PresetId::Normal => {
            state.volume = state.volume.min(100);
            state.voice_clarity = false;
            state.limiter_enabled = false;
        }
        PresetId::Cinema => {
            state.volume = 150;
            state.voice_clarity = true;
            state.limiter_enabled = true;
        }
        PresetId::MaxBoost => {
            if state.volume < 200 {
                state.volume = 200;
            } else {
                state.volume = state.volume.min(300);
            }
            state.voice_clarity = true;
            state.limiter_enabled = true;
        }
    }
}

/// Aplica el estado actual a WASAPI (0–100%), Equalizer APO (`voxboost.txt`),
/// persistencia JSON (`state.json`) y notifica al frontend.
pub fn apply_audio_and_dsp(app: &AppHandle, state: &AudioState) {
    let wasapi_vol = state.volume.min(100);
    if let Err(err) = audio::set_master_volume(wasapi_vol) {
        eprintln!("[VoxBoost] Error al ajustar volumen WASAPI: {err}");
    }
    if let Err(err) = audio::set_mute(state.muted) {
        eprintln!("[VoxBoost] Error al ajustar mute WASAPI: {err}");
    }

    sync_dsp_file_only(app, state);
    crate::tray::update_tray_tooltip(app, state);
    let data_dir = app_data_dir(app);
    save_state(&data_dir, state);
    let _ = app.emit("audio-state-changed", state.clone());
}

/// Actualiza únicamente `voxboost.txt` (útil cuando el cambio provino de teclas multimedia).
pub fn sync_dsp_file_only(app: &AppHandle, state: &AudioState) {
    let data_dir = app_data_dir(app);
    let dsp_file = voxboost_dsp_file_path(&data_dir);
    let status = dsp::detect_apo_status(&dsp_file);
    let install_path = status.install_path.as_deref().map(Path::new);
    let content = dsp::render_dsp_config(state, install_path);
    if let Err(err) = dsp::write_voxboost_config(&dsp_file, &content) {
        eprintln!("[VoxBoost] Error al escribir voxboost.txt: {err}");
    }
}
