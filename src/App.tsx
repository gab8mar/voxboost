import { DspControls } from "./components/DspControls";
import { Header } from "./components/Header";
import { PresetSelector } from "./components/PresetSelector";
import { SetupBanner } from "./components/SetupBanner";
import { UpdateBanner } from "./components/UpdateBanner";
import { VolumeSlider } from "./components/VolumeSlider";
import { useVoxBoost } from "./hooks/useVoxBoost";

interface FooterToggleProps {
  label: string;
  checked: boolean;
  accent?: "green" | "yellow";
  onToggle: () => void;
}

function FooterToggle({
  label,
  checked,
  accent = "green",
  onToggle,
}: FooterToggleProps) {
  return (
    <div className="flex items-center justify-between px-0.5">
      <span className="text-[9.5px] text-neutral-500">{label}</span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={onToggle}
        className={`relative inline-flex h-3.5 w-6 shrink-0 cursor-pointer items-center rounded-full transition-colors ${
          checked
            ? accent === "yellow"
              ? "bg-[#FACC15]"
              : "bg-[#22C55E]"
            : "bg-[#2A2A2A]"
        }`}
      >
        <span
          className={`inline-block h-2.5 w-2.5 transform rounded-full bg-[#0A0A0A] shadow transition-transform ${
            checked ? "translate-x-3" : "translate-x-0.5"
          }`}
        />
      </button>
    </div>
  );
}

export default function App() {
  const {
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
  } = useVoxBoost();

  const needsSetup =
    apoStatus !== null && (!apoStatus.installed || !apoStatus.voxboostIncluded);

  return (
    <main className="flex h-screen w-screen flex-col gap-2 border border-[#262626] bg-[#0A0A0A] px-3 py-2.5">
      <div className="shrink-0">
        <Header
          volume={state.volume}
          muted={state.muted}
          onToggleMute={toggleMute}
          onOpenTaskbarSettings={openTaskbarSettings}
        />
      </div>

      <div className="vox-scroll flex min-h-0 flex-1 flex-col gap-1.5 overflow-y-auto pr-0.5">
        {updateInfo && (
          <UpdateBanner
            info={updateInfo}
            updating={updating}
            error={updateError}
            onUpdate={installUpdate}
            onDismiss={dismissUpdate}
          />
        )}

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

      <div className="flex shrink-0 flex-col gap-1.5 border-t border-[#1A1A1A] pt-2">
        <PresetSelector
          activePreset={state.activePreset}
          onSelect={applyPreset}
        />

        <footer className="flex flex-col gap-1 pt-0.5">
          <FooterToggle
            label="Abrir con Plex / Navegadores"
            checked={state.mediaWatcher}
            accent="yellow"
            onToggle={() => setMediaWatcher(!state.mediaWatcher)}
          />
          <FooterToggle
            label="Iniciar con Windows"
            checked={state.autostart}
            accent="green"
            onToggle={() => setAutostart(!state.autostart)}
          />
        </footer>
      </div>
    </main>
  );
}
