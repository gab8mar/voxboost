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
  } = useVoxBoost();

  const needsSetup =
    apoStatus !== null && (!apoStatus.installed || !apoStatus.voxboostIncluded);

  return (
    <main className="flex h-screen w-screen flex-col justify-between border border-[#262626] bg-[#0A0A0A] p-3">
      <div className="flex flex-col gap-2">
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
      </div>
    </main>
  );
}
