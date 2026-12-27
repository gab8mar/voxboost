import { DspControls } from "./components/DspControls";
import { Header } from "./components/Header";
import { PresetSelector } from "./components/PresetSelector";
import { SetupBanner } from "./components/SetupBanner";
import { VolumeSlider } from "./components/VolumeSlider";
import { useVoxBoost } from "./hooks/useVoxBoost";

export default function App() {
  const {
    state,
    apoStatus,
    busySetup,
    setupError,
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
  } = useVoxBoost();

  const needsSetup =
    apoStatus !== null && (!apoStatus.installed || !apoStatus.voxboostIncluded);

  return (
    <main className="flex h-screen w-screen flex-col justify-between border border-[#262626] bg-[#0A0A0A] px-3 py-2.5">
      <div className="flex flex-col gap-1.5">
        <Header
          volume={state.volume}
          muted={state.muted}
          onToggleMute={toggleMute}
          onOpenTaskbarSettings={openTaskbarSettings}
        />

        {needsSetup && apoStatus && (
          <SetupBanner
            status={apoStatus}
            busy={busySetup}
            error={setupError}
            onDownload={openApoDownload}
            onSetupInclude={runApoInclude}
            onRefresh={refreshApoStatus}
          />
        )}

        <VolumeSlider
          volume={state.volume}
          muted={state.muted}
          onChange={setVolume}
        />

        <DspControls
          voiceClarity={state.voiceClarity}
          limiterEnabled={state.limiterEnabled}
          onToggleVoiceClarity={setVoiceClarity}
          onToggleLimiter={setLimiter}
        />
      </div>

      <div className="flex flex-col gap-1.5">
        <PresetSelector
          activePreset={state.activePreset}
          onSelect={applyPreset}
        />

        <footer className="flex items-center justify-between px-0.5 pt-0.5">
          <span className="text-[9.5px] text-neutral-500">
            Iniciar con Windows
          </span>
          <button
            type="button"
            role="switch"
            aria-checked={state.autostart}
            onClick={() => setAutostart(!state.autostart)}
            className={`relative inline-flex h-3.5 w-6 shrink-0 cursor-pointer items-center rounded-full transition-colors ${
              state.autostart ? "bg-[#22C55E]" : "bg-[#2A2A2A]"
            }`}
          >
            <span
              className={`inline-block h-2.5 w-2.5 transform rounded-full bg-[#0A0A0A] shadow transition-transform ${
                state.autostart ? "translate-x-3" : "translate-x-0.5"
              }`}
            />
          </button>
        </footer>
      </div>
    </main>
  );
}
