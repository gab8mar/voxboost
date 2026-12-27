import type { CSSProperties } from "react";
import { calculatePreampDb } from "../types/audio";

interface VolumeSliderProps {
  volume: number;
  muted: boolean;
  onChange: (volume: number) => void;
}

export function VolumeSlider({ volume, muted, onChange }: VolumeSliderProps) {
  const isBoost = volume > 100;
  const effectivePercent = (volume / 300) * 100;
  const accentColor = muted ? "#525252" : isBoost ? "#FACC15" : "#22C55E";
  const accentGlow = muted
    ? "rgba(82, 82, 82, 0.3)"
    : isBoost
      ? "rgba(250, 204, 21, 0.45)"
      : "rgba(34, 197, 94, 0.45)";
  const preampDb = calculatePreampDb(volume);

  const trackBackground = isBoost && !muted
    ? `linear-gradient(90deg, #22C55E 0%, #22C55E 33.33%, #FACC15 33.33%, #FACC15 ${effectivePercent}%, #262626 ${effectivePercent}%, #262626 100%)`
    : `linear-gradient(90deg, ${accentColor} 0%, ${accentColor} ${effectivePercent}%, #262626 ${effectivePercent}%, #262626 100%)`;

  const sliderStyle = {
    "--thumb-color": accentColor,
    "--thumb-glow": accentGlow,
  } as CSSProperties;

  return (
    <section className="rounded-xl border border-[#262626] bg-[#161616] px-3 py-2">
      <div className="mb-1 flex items-baseline justify-between">
        <span
          className="text-[22px] font-bold leading-none tabular-nums tracking-tight transition-colors"
          style={{ color: muted ? "#737373" : isBoost ? "#FACC15" : "#FFFFFF" }}
        >
          {volume}%
        </span>
        <span className="text-[10px] font-medium tabular-nums text-neutral-500">
          {isBoost ? `DSP +${preampDb.toFixed(1)} dB` : "WASAPI 0.0 dB"}
        </span>
      </div>

      <div className="relative flex h-6 items-center">
        <div
          className="pointer-events-none absolute left-0 right-0 h-2 rounded-full"
          style={{ background: trackBackground }}
        />
        {/* Marca visual del límite nativo 100% */}
        <div
          className="pointer-events-none absolute h-3.5 w-[2px] -translate-x-1/2 rounded-full bg-white/50"
          style={{ left: "33.333%" }}
          title="100% Volumen nativo"
        />
        <input
          type="range"
          min={0}
          max={300}
          step={1}
          value={volume}
          onChange={(e) => onChange(Number(e.target.value))}
          style={sliderStyle}
          aria-label="Volumen VoxBoost"
          className="vox-slider relative z-10 w-full"
        />
      </div>

      <div className="mt-0.5 flex justify-between text-[9px] font-medium text-neutral-600">
        <span>0%</span>
        <span className="pl-2 text-neutral-400">100%</span>
        <span className={isBoost && !muted ? "text-[#FACC15]/80" : ""}>300%</span>
      </div>
    </section>
  );
}
