use std::sync::Arc;
use std::thread;
use std::time::Duration;

use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::AUDIO_VOLUME_NOTIFICATION_DATA;
use windows_core::{implement, Result as WinResult};

use super::wasapi::{get_default_endpoint_volume, ComGuard, VOXBOOST_CONTEXT_GUID};

pub type VolumeChangeHandler = Arc<dyn Fn(u16, bool) + Send + Sync + 'static>;

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback {
    on_change: VolumeChangeHandler,
}

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(&self, pnotify: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> WinResult<()> {
        if pnotify.is_null() {
            return Ok(());
        }
        let data = unsafe { &*pnotify };
        // Ignora cambios propios de VoxBoost para evitar bucles.
        if data.guidEventContext == VOXBOOST_CONTEXT_GUID {
            return Ok(());
        }
        let volume_percent = (data.fMasterVolume.clamp(0.0, 1.0) * 100.0).round() as u16;
        let muted = data.bMuted.as_bool();
        (self.on_change)(volume_percent, muted);
        Ok(())
    }
}

/// Inicia un hilo dedicado que escucha cambios externos de volumen/mute
/// (por ejemplo teclas multimedia del teclado o mezclador de Windows).
pub fn start_volume_listener<F>(handler: F)
where
    F: Fn(u16, bool) + Send + Sync + 'static,
{
    let handler: VolumeChangeHandler = Arc::new(handler);

    thread::Builder::new()
        .name("voxboost-wasapi-listener".to_string())
        .spawn(move || {
            let _com = match ComGuard::init() {
                Ok(guard) => guard,
                Err(err) => {
                    eprintln!("[VoxBoost] No se pudo iniciar COM en listener WASAPI: {err}");
                    return;
                }
            };

            let endpoint = match get_default_endpoint_volume() {
                Ok(ep) => ep,
                Err(err) => {
                    eprintln!("[VoxBoost] No se pudo obtener endpoint WASAPI: {err}");
                    return;
                }
            };

            let callback: IAudioEndpointVolumeCallback = VolumeCallback { on_change: handler }.into();

            if let Err(err) = unsafe { endpoint.RegisterControlChangeNotify(&callback) } {
                eprintln!("[VoxBoost] No se pudo registrar callback WASAPI: {err}");
                return;
            }

            // Mantiene el hilo, el endpoint y el callback vivos mientras corre la app.
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        })
        .ok();
}
