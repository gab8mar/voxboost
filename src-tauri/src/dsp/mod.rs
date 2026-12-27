pub mod apo_detector;
pub mod config_writer;

use thiserror::Error;

pub use apo_detector::{
    build_updated_config_txt, detect_apo_status, ensure_voxboost_included,
    resolve_voxboost_file_path, ApoStatus,
};
pub use config_writer::{calculate_preamp_db, render_dsp_config, write_voxboost_config};

#[derive(Debug, Error)]
pub enum DspError {
    #[error("Error de E/S al actualizar configuración DSP: {0}")]
    Io(#[from] std::io::Error),
    #[error("Equalizer APO no está instalado en este equipo")]
    ApoNotInstalled,
    #[error("No se encontró el archivo config.txt de Equalizer APO")]
    ConfigNotFound,
    #[error("No se pudo obtener permisos de administrador para editar config.txt")]
    ElevationFailed,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::apo_detector::{build_updated_config_txt, is_voxboost_included_in_content};
    use crate::state::{AudioState, PresetId};

    #[test]
    fn preamp_is_zero_up_to_100_percent() {
        assert_eq!(calculate_preamp_db(0), 0.0);
        assert_eq!(calculate_preamp_db(50), 0.0);
        assert_eq!(calculate_preamp_db(100), 0.0);
    }

    #[test]
    fn preamp_scales_from_0_1_to_18_db() {
        assert!((calculate_preamp_db(101) - 0.1).abs() < 0.05);
        assert!((calculate_preamp_db(300) - 18.0).abs() < 0.05);
        let mid = calculate_preamp_db(200);
        assert!(mid > 8.5 && mid < 9.5, "mid preamp unexpected: {mid}");
    }

    #[test]
    fn render_normal_state_keeps_zero_preamp_and_no_filters() {
        let state = AudioState {
            volume: 80,
            muted: false,
            voice_clarity: false,
            limiter_enabled: true,
            active_preset: PresetId::Normal,
            autostart: false,
            media_watcher: false,
        };
        let cfg = render_dsp_config(&state, None);
        assert!(cfg.contains("Preamp: 0.0 dB"));
        assert!(!cfg.contains("Filter: ON HPQ"));
    }

    #[test]
    fn render_cinema_state_includes_voice_filters_and_limiter_margin() {
        let state = AudioState {
            volume: 150,
            muted: false,
            voice_clarity: true,
            limiter_enabled: true,
            active_preset: PresetId::Cinema,
            autostart: false,
            media_watcher: false,
        };
        let cfg = render_dsp_config(&state, None);
        let expected_base = calculate_preamp_db(150);
        let expected_eff = ((expected_base - 0.5) * 10.0).round() / 10.0;
        assert!(cfg.contains(&format!("Preamp: {:.1} dB", expected_eff)));
        assert!(cfg.contains("Filter: ON HPQ Fc 85 Hz Q 0.707"));
        assert!(cfg.contains("Filter: ON PK Fc 300 Hz Gain -2.5 dB Q 1.2"));
        assert!(cfg.contains("Filter: ON PK Fc 2200 Hz Gain 5.0 dB Q 1.0"));
        assert!(cfg.contains("LoudnessCorrection:"));
    }

    #[test]
    fn detect_include_requires_relative_include_and_no_default_preamp() {
        assert!(!is_voxboost_included_in_content("# Include: voxboost.txt\n"));
        assert!(!is_voxboost_included_in_content(
            "Preamp: -6 dB\nInclude: C:\\Users\\Me\\AppData\\Roaming\\VoxBoost\\voxboost.txt\n"
        ));
        assert!(!is_voxboost_included_in_content(
            "Preamp: -6 dB\nInclude: voxboost.txt\n"
        ));
        assert!(is_voxboost_included_in_content("include: voxboost.txt"));
        assert!(is_voxboost_included_in_content(
            "# Preamp: -6 dB # Desactivado por VoxBoost\r\nInclude: voxboost.txt\r\n"
        ));
    }

    #[test]
    fn build_config_disables_defaults_migrates_appdata_and_is_idempotent() {
        let original = "\u{feff}Preamp: -6 dB\r\nInclude: example.txt\r\nGraphicEQ: 25 0; 40 0\r\nInclude: C:\\Users\\Pedrito\\AppData\\Roaming\\com.gab8mar.voxboost\\voxboost.txt\r\n";
        let updated = build_updated_config_txt(original);
        assert!(!updated.starts_with('\u{feff}'));
        assert!(updated.contains("# Preamp: -6 dB # Desactivado por VoxBoost"));
        assert!(updated.contains("# Include: example.txt # Desactivado por VoxBoost"));
        assert!(updated.contains("GraphicEQ: 25 0; 40 0"));
        assert!(!updated.contains("AppData"));
        assert_eq!(updated.matches("Include: voxboost.txt").count(), 1);
        assert!(is_voxboost_included_in_content(&updated));

        // Idempotente
        assert_eq!(build_updated_config_txt(&updated), updated);
    }
}
