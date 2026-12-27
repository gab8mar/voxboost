import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ApoStatus, AudioState, PresetId, UpdateInfo } from "../types/audio";

const DEFAULT_STATE: AudioState = {
  volume: 100,
  muted: false,
  voiceClarity: false,
  limiterEnabled: true,
  activePreset: "normal",
  autostart: false,
  mediaWatcher: false,
};

export function useVoxBoost() {
  const [state, setState] = useState<AudioState>(DEFAULT_STATE);
  const [apoStatus, setApoStatus] = useState<ApoStatus | null>(null);
  const [busySetup, setBusySetup] = useState(false);
  const [setupError, setSetupError] = useState<string | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [updating, setUpdating] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);

  const refreshApoStatus = useCallback(async () => {
    try {
      const status = await invoke<ApoStatus>("get_apo_status");
      setApoStatus(status);
      setSetupError(null);
    } catch {
      // Ignora si aún no está disponible
    }
  }, []);

  useEffect(() => {
    invoke<AudioState>("get_audio_state")
      .then(setState)
      .catch(() => {});

    invoke<UpdateInfo | null>("get_available_update")
      .then((info) => {
        if (info) setUpdateInfo(info);
      })
      .catch(() => {});

    refreshApoStatus();

    let unlistenState: (() => void) | undefined;
    let unlistenUpdate: (() => void) | undefined;

    listen<AudioState>("audio-state-changed", (event) => {
      setState(event.payload);
    }).then((fn) => {
      unlistenState = fn;
    });

    listen<UpdateInfo>("update-available", (event) => {
      setUpdateInfo(event.payload);
      setUpdateError(null);
    }).then((fn) => {
      unlistenUpdate = fn;
    });

    return () => {
      if (unlistenState) unlistenState();
      if (unlistenUpdate) unlistenUpdate();
    };
  }, [refreshApoStatus]);

  const setVolume = useCallback((volume: number) => {
    const clamped = Math.max(0, Math.min(300, Math.round(volume)));
    setState((prev) => ({
      ...prev,
      volume: clamped,
      muted: clamped > 0 ? false : prev.muted,
    }));
    invoke<AudioState>("set_volume", { volume: clamped })
      .then(setState)
      .catch(() => {});
  }, []);

  const toggleMute = useCallback(() => {
    setState((prev) => {
      const next = !prev.muted;
      invoke<AudioState>("set_mute", { muted: next })
        .then(setState)
        .catch(() => {});
      return { ...prev, muted: next };
    });
  }, []);

  const setVoiceClarity = useCallback((enabled: boolean) => {
    setState((prev) => ({ ...prev, voiceClarity: enabled }));
    invoke<AudioState>("set_voice_clarity", { enabled })
      .then(setState)
      .catch(() => {});
  }, []);

  const setLimiter = useCallback((enabled: boolean) => {
    setState((prev) => ({ ...prev, limiterEnabled: enabled }));
    invoke<AudioState>("set_limiter", { enabled })
      .then(setState)
      .catch(() => {});
  }, []);

  const applyPreset = useCallback((preset: PresetId) => {
    invoke<AudioState>("apply_preset", { preset })
      .then(setState)
      .catch(() => {});
  }, []);

  const runApoInclude = useCallback(async () => {
    setBusySetup(true);
    setSetupError(null);
    try {
      const status = await invoke<ApoStatus>("setup_apo_include");
      setApoStatus(status);
      if (!status.voxboostIncluded) {
        setSetupError("Acepta el permiso de administrador y vuelve a comprobar.");
      }
    } catch (err) {
      setSetupError(typeof err === "string" ? err : "No se pudo configurar Equalizer APO.");
    } finally {
      setBusySetup(false);
    }
  }, []);

  const openApoDownload = useCallback(() => {
    invoke("open_apo_download").catch(() => {});
  }, []);

  const openTaskbarSettings = useCallback(() => {
    invoke("open_taskbar_settings").catch(() => {});
  }, []);

  const setAutostart = useCallback((enabled: boolean) => {
    setState((prev) => ({ ...prev, autostart: enabled }));
    invoke<AudioState>("set_autostart", { enabled })
      .then(setState)
      .catch(() => {});
  }, []);

  const setMediaWatcher = useCallback((enabled: boolean) => {
    setState((prev) => ({ ...prev, mediaWatcher: enabled }));
    invoke<AudioState>("set_media_watcher", { enabled })
      .then(setState)
      .catch(() => {});
  }, []);

  const installUpdate = useCallback(async () => {
    setUpdating(true);
    setUpdateError(null);
    try {
      await invoke("install_update");
    } catch (err) {
      setUpdateError(typeof err === "string" ? err : "No se pudo iniciar la actualización.");
    } finally {
      setUpdating(false);
    }
  }, []);

  const dismissUpdate = useCallback(() => {
    setUpdateInfo(null);
    setUpdateError(null);
    invoke("dismiss_update").catch(() => {});
  }, []);

  return {
    state,
    apoStatus,
    busySetup,
    setupError,
    updateInfo,
    updating,
    updateError,
    setVolume,
    toggleMute,
    setVoiceClarity,
    setLimiter,
    applyPreset,
    runApoInclude,
    refreshApoStatus,
    openApoDownload,
    openTaskbarSettings,
    setAutostart,
    setMediaWatcher,
    installUpdate,
    dismissUpdate,
  };
}
