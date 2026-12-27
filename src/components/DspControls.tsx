import { ShieldCheck, Sparkles } from "lucide-react";

interface DspControlsProps {
  voiceClarity: boolean;
  limiterEnabled: boolean;
  onToggleVoiceClarity: (enabled: boolean) => void;
  onToggleLimiter: (enabled: boolean) => void;
}

interface SwitchRowProps {
  icon: React.ReactNode;
  title: string;
  subtitle: string;
  checked: boolean;
  accent: "yellow" | "green";
  onToggle: (next: boolean) => void;
}

function SwitchRow({
  icon,
  title,
  subtitle,
  checked,
  accent,
  onToggle,
}: SwitchRowProps) {
  const activeTrack =
    accent === "yellow" ? "bg-[#FACC15]" : "bg-[#22C55E]";
  const activeIcon =
    accent === "yellow" ? "text-[#FACC15]" : "text-[#22C55E]";

  return (
    <button
      type="button"
      onClick={() => onToggle(!checked)}
      className="flex w-full cursor-pointer items-center justify-between rounded-lg px-2 py-1.5 text-left transition-colors hover:bg-white/[0.04]"
    >
      <div className="flex items-center gap-2">
        <span className={checked ? activeIcon : "text-neutral-500"}>{icon}</span>
        <div className="leading-tight">
          <div className="text-[11px] font-medium text-neutral-100">{title}</div>
          <div className="text-[9.5px] text-neutral-500">{subtitle}</div>
        </div>
      </div>

      <span
        className={`relative inline-flex h-4 w-7 shrink-0 items-center rounded-full transition-colors ${
          checked ? activeTrack : "bg-[#2A2A2A]"
        }`}
      >
        <span
          className={`inline-block h-3 w-3 transform rounded-full bg-[#0A0A0A] shadow transition-transform ${
            checked ? "translate-x-3.5" : "translate-x-0.5"
          }`}
        />
      </span>
    </button>
  );
}

export function DspControls({
  voiceClarity,
  limiterEnabled,
  onToggleVoiceClarity,
  onToggleLimiter,
}: DspControlsProps) {
  return (
    <section className="rounded-xl border border-[#262626] bg-[#161616] p-1">
      <SwitchRow
        icon={<Sparkles className="h-3.5 w-3.5" />}
        title="Voz Nítida (Modo Cine)"
        subtitle="HP 85 Hz · Vocal +5 dB · 300 Hz -2.5 dB"
        checked={voiceClarity}
        accent="yellow"
        onToggle={onToggleVoiceClarity}
      />
      <div className="mx-2 my-0.5 h-px bg-[#262626]" />
      <SwitchRow
        icon={<ShieldCheck className="h-3.5 w-3.5" />}
        title="Limitador Anti-Distorsión"
        subtitle="Techo estricto a -0.5 dB"
        checked={limiterEnabled}
        accent="green"
        onToggle={onToggleLimiter}
      />
    </section>
  );
}
