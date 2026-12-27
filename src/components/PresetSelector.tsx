import type { PresetId } from "../types/audio";

interface PresetSelectorProps {
  activePreset: PresetId;
  onSelect: (preset: PresetId) => void;
}

const PRESETS: { id: PresetId; label: string; hint: string }[] = [
  { id: "normal", label: "Normal", hint: "0–100%" },
  { id: "cinema", label: "Cine / Plex", hint: "150%" },
  { id: "max_boost", label: "Máximo", hint: "300%" },
];

export function PresetSelector({ activePreset, onSelect }: PresetSelectorProps) {
  return (
    <section className="grid grid-cols-3 gap-1.5">
      {PRESETS.map((preset) => {
        const active = activePreset === preset.id;
        const isBoostPreset = preset.id !== "normal";
        return (
          <button
            key={preset.id}
            type="button"
            onClick={() => onSelect(preset.id)}
            className={`cursor-pointer rounded-lg border px-2 py-1.5 text-center transition-all ${
              active
                ? isBoostPreset
                  ? "border-[#FACC15]/70 bg-[#FACC15]/15 text-[#FACC15]"
                  : "border-[#22C55E]/70 bg-[#22C55E]/15 text-[#22C55E]"
                : "border-[#262626] bg-[#161616] text-neutral-300 hover:border-neutral-600 hover:text-white"
            }`}
          >
            <div className="text-[10.5px] font-semibold leading-tight">
              {preset.label}
            </div>
            <div
              className={`text-[9px] leading-tight ${
                active ? "opacity-80" : "text-neutral-500"
              }`}
            >
              {preset.hint}
            </div>
          </button>
        );
      })}
    </section>
  );
}
