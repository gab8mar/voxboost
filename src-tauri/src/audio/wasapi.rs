use thiserror::Error;
use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows_core::GUID;

/// GUID único para identificar cambios de volumen/mute originados por VoxBoost
/// y evitar bucles de retroalimentación en el callback de WASAPI.
pub const VOXBOOST_CONTEXT_GUID: GUID = GUID::from_u128(0x8e4f9a21_5b3c_4d7e_9a12_7c6e5f4d3b2a);

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("Error de COM/WASAPI: {0}")]
    Windows(#[from] windows_core::Error),
    #[error("No se pudo inicializar COM: {0:?}")]
    ComInit(windows_core::HRESULT),
}

pub(crate) struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    pub(crate) fn init() -> Result<Self, AudioError> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr == S_OK || hr == S_FALSE {
            Ok(Self { should_uninit: true })
        } else if hr == RPC_E_CHANGED_MODE {
            // El hilo ya tiene COM inicializado (por ejemplo STA de WebView2).
            Ok(Self {
                should_uninit: false,
            })
        } else {
            Err(AudioError::ComInit(hr))
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

pub(crate) fn get_default_endpoint_volume() -> Result<IAudioEndpointVolume, AudioError> {
    let enumerator: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? };
    let endpoint: IAudioEndpointVolume = unsafe { device.Activate(CLSCTX_ALL, None)? };
    Ok(endpoint)
}

/// Obtiene el volumen maestro actual de Windows en rango 0..=100.
pub fn get_master_volume() -> Result<u16, AudioError> {
    let _com = ComGuard::init()?;
    let endpoint = get_default_endpoint_volume()?;
    let scalar = unsafe { endpoint.GetMasterVolumeLevelScalar()? };
    Ok((scalar.clamp(0.0, 1.0) * 100.0).round() as u16)
}

/// Ajusta el volumen maestro nativo de Windows (restringido a 0..=100).
pub fn set_master_volume(percent: u16) -> Result<(), AudioError> {
    let _com = ComGuard::init()?;
    let endpoint = get_default_endpoint_volume()?;
    let scalar = (percent.min(100) as f32) / 100.0;
    unsafe {
        endpoint.SetMasterVolumeLevelScalar(scalar, &VOXBOOST_CONTEXT_GUID)?;
    }
    Ok(())
}

/// Obtiene el estado de silencio (mute) actual de Windows.
pub fn get_mute() -> Result<bool, AudioError> {
    let _com = ComGuard::init()?;
    let endpoint = get_default_endpoint_volume()?;
    let muted = unsafe { endpoint.GetMute()? };
    Ok(muted.as_bool())
}

/// Activa o desactiva el silencio (mute) del dispositivo predeterminado de Windows.
pub fn set_mute(muted: bool) -> Result<(), AudioError> {
    let _com = ComGuard::init()?;
    let endpoint = get_default_endpoint_volume()?;
    unsafe {
        endpoint.SetMute(muted, &VOXBOOST_CONTEXT_GUID)?;
    }
    Ok(())
}
