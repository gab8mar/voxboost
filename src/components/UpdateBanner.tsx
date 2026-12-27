import { ArrowUpCircle, X } from "lucide-react";
import type { UpdateInfo } from "../types/audio";

interface UpdateBannerProps {
  info: UpdateInfo;
  updating: boolean;
  error: string | null;
  onUpdate: () => void;
  onDismiss: () => void;
}

export function UpdateBanner({
  info,
  updating,
  error,
  onUpdate,
  onDismiss,
}: UpdateBannerProps) {
  return (
    <section className="rounded-xl border border-[#22C55E]/40 bg-[#22C55E]/[0.08] px-2.5 py-1.5">
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-start gap-1.5">
          <ArrowUpCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#22C55E]" />
          <div className="min-w-0">
            <p className="text-[10.5px] font-semibold leading-tight text-[#22C55E]">
              Nueva versión v{info.latestVersion}
            </p>
            <p className="text-[9.5px] leading-snug text-neutral-300">
              Tienes v{info.currentVersion}. ¿Quieres actualizar?
            </p>
            {error && <p className="mt-0.5 text-[9px] text-red-400">{error}</p>}
          </div>
        </div>
        <button
          type="button"
          onClick={onDismiss}
          title="Ahora no"
          className="cursor-pointer rounded p-0.5 text-neutral-500 hover:text-white"
        >
          <X className="h-3 w-3" />
        </button>
      </div>

      <div className="mt-1.5 flex items-center gap-1.5 pl-5">
        <button
          type="button"
          disabled={updating}
          onClick={onUpdate}
          className="cursor-pointer rounded-md bg-[#22C55E] px-2 py-0.5 text-[9.5px] font-semibold text-[#0A0A0A] hover:brightness-110 disabled:opacity-60"
        >
          {updating ? "Descargando..." : "Actualizar"}
        </button>
        <button
          type="button"
          disabled={updating}
          onClick={onDismiss}
          className="cursor-pointer rounded-md border border-[#262626] bg-[#161616] px-2 py-0.5 text-[9.5px] text-neutral-300 hover:text-white disabled:opacity-60"
        >
          Ahora no
        </button>
      </div>
    </section>
  );
}
