import { Settings2, Volume2, VolumeX, Zap } from "lucide-react";
import { calculatePreampDb } from "../types/audio";

interface HeaderProps {
  volume: number;
  muted: boolean;
  onToggleMute: () => void;
  onOpenTaskbarSettings: () => void;
}

export function Header({
  volume,
  muted,
  onToggleMute,
  onOpenTaskbarSettings,
}: HeaderProps) {
  const isBoost = volume > 100 && !muted;
  const preampDb = calculatePreampDb(volume);

  return (
    <header className="flex items-center justify-between">
      <div className="flex items-center gap-2">
        <div
          className={`flex h-7 w-7 items-center justify-center rounded-lg border transition-colors ${
            isBoost
              ? "border-[#FACC15]/40 bg-[#FACC15]/10 text-[#FACC15]"
              : "border-[#262626] bg-[#161616] text-[#22C55E]"
          }`}
        >
          {isBoost ? <Zap className="h-3.5 w-3.5" /> : <Volume2 className="h-3.5 w-3.5" />}
        </div>
        <div className="leading-tight">
          <div className="flex items-center gap-1.5">
            <h1 className="text-[13px] font-semibold tracking-tight text-white">
              VoxBoost
            </h1>
            {isBoost && (
              <span className="rounded bg-[#FACC15]/15 px-1.5 py-0.5 text-[9px] font-semibold text-[#FACC15]">
                +{preampDb.toFixed(1)} dB
              </span>
            )}
          </div>
          <p className="text-[10px] text-neutral-500">
            {muted ? "Silenciado" : isBoost ? "Zona de Boost" : "Volumen nativo"}
          </p>
        </div>
      </div>

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={onOpenTaskbarSettings}
          title="Ocultar icono nativo de Windows"
          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-lg border border-[#262626] bg-[#161616] text-neutral-400 transition-colors hover:border-neutral-600 hover:text-white"
        >
          <Settings2 className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          onClick={onToggleMute}
          title={muted ? "Activar sonido" : "Silenciar"}
          className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-lg border transition-colors ${
            muted
              ? "border-red-500/40 bg-red-500/15 text-red-400 hover:bg-red-500/25"
              : "border-[#262626] bg-[#161616] text-neutral-300 hover:border-neutral-600 hover:text-white"
          }`}
        >
          {muted ? <VolumeX className="h-3.5 w-3.5" /> : <Volume2 className="h-3.5 w-3.5" />}
        </button>
      </div>
    </header>
  );
}
