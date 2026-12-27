use std::fs;
use std::path::Path;

use crate::state::AudioState;

use super::DspError;

/// Nombres de plugins VST limitadores compatibles si el usuario los instala en Equalizer APO.
const KNOWN_LIMITER_VSTS: &[&str] = &[
    "LoudMax64.dll",
    "Limiter6.dll",
    "W1Limiter.dll",
    "ReaComp.dll",
];

/// Calcula la ganancia digital (Preamp) en dB para el volumen unificado 0%–300%.
/// - 0% a 100%: 0.0 dB (el volumen lo controla Windows vía WASAPI).
/// - 101% a 300%: interpolación lineal progresiva desde +0.1 dB hasta +18.0 dB.
pub fn calculate_preamp_db(volume: u16) -> f32 {
    if volume <= 100 {
        return 0.0;
    }
    let v = volume.clamp(101, 300);
    let raw = 0.1 + ((v - 101) as f32 / 199.0) * 17.9;
    (raw * 10.0).round() / 10.0
}

fn find_limiter_vst(apo_install_path: Option<&Path>) -> Option<String> {
    let base = apo_install_path?;
    let vst_dir = base.join("VSTPlugins");
    if !vst_dir.is_dir() {
        return None;
    }
    for name in KNOWN_LIMITER_VSTS {
        let candidate = vst_dir.join(name);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

/// Genera el contenido completo de `voxboost.txt` con sintaxis válida de Equalizer APO.
pub fn render_dsp_config(state: &AudioState, apo_install_path: Option<&Path>) -> String {
    let base_preamp = calculate_preamp_db(state.volume);
    let limiter_vst = if state.limiter_enabled {
        find_limiter_vst(apo_install_path)
    } else {
        None
    };

    // Cuando el limitador está activo en zona de Boost o con filtros activos y no hay VST externo,
    // aplicamos un margen de seguridad estricto de -0.5 dB.
    let apply_ceiling_offset =
        state.limiter_enabled && limiter_vst.is_none() && (state.volume > 100 || state.voice_clarity);
    let effective_preamp = if apply_ceiling_offset {
        ((base_preamp - 0.5) * 10.0).round() / 10.0
    } else {
        base_preamp
    };

    let mut lines = Vec::new();
    lines.push("# Generado automáticamente por VoxBoost — no editar manualmente".to_string());
    lines.push(format!(
        "# Volumen: {}% | Preamp base: {:+.1} dB | Voz Nítida: {} | Limitador: {}",
        state.volume,
        base_preamp,
        if state.voice_clarity { "ON" } else { "OFF" },
        if state.limiter_enabled { "ON" } else { "OFF" }
    ));

    if state.limiter_enabled && effective_preamp != base_preamp {
        lines.push("# Margen anti-distorsión aplicado: -0.5 dB".to_string());
    }

    lines.push(format!("Preamp: {:.1} dB", effective_preamp));

    if state.voice_clarity {
        lines.push(String::new());
        lines.push("# Voz Nítida (Modo Cine)".to_string());
        lines.push("Filter: ON HPQ Fc 85 Hz Q 0.707".to_string());
        lines.push("Filter: ON PK Fc 300 Hz Gain -2.5 dB Q 1.2".to_string());
        lines.push("Filter: ON PK Fc 2200 Hz Gain 5.0 dB Q 1.0".to_string());
        lines.push(
            "LoudnessCorrection: State 1 ReferenceLevel -18 ReferenceOffset 0 Attenuation 0.5"
                .to_string(),
        );
    }

    if let Some(vst_path) = limiter_vst {
        lines.push(String::new());
        lines.push("# Limitador Anti-Distorsión (VST ceiling -0.5 dB)".to_string());
        lines.push(format!("VSTPlugin: Library \"{vst_path}\""));
    } else if state.limiter_enabled && state.volume > 100 {
        lines.push(String::new());
        lines.push("# Limitador Anti-Distorsión activo: techo estricto -0.5 dB".to_string());
    }

    lines.push(String::new());
    lines.join("\n")
}

/// Escribe de forma atómica el archivo `voxboost.txt` para actualización en tiempo real.
pub fn write_voxboost_config(voxboost_file_path: &Path, content: &str) -> Result<(), DspError> {
    if let Some(parent) = voxboost_file_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = voxboost_file_path.with_extension("txt.tmp");
    fs::write(&tmp_path, content)?;
    if voxboost_file_path.exists() {
        let _ = fs::remove_file(voxboost_file_path);
    }
    fs::rename(&tmp_path, voxboost_file_path)?;
    Ok(())
}
