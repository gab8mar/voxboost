import { AlertTriangle, Download, Link2, RefreshCw } from "lucide-react";
import type { ApoStatus } from "../types/audio";

interface SetupBannerProps {
  status: ApoStatus;
  busy: boolean;
  error: string | null;
  onDownload: () => void;
  onSetupInclude: () => void;
  onRefresh: () => void;
}

export function SetupBanner({
  status,
  busy,
  error,
  onDownload,
  onSetupInclude,
  onRefresh,
}: SetupBannerProps) {
  if (status.installed && status.voxboostIncluded) {
    return null;
  }

  return (
    <section className="rounded-xl border border-[#FACC15]/40 bg-[#FACC15]/[0.07] px-2.5 py-1.5">
      <div className="flex items-start gap-2">
        <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#FACC15]" />
        <div className="min-w-0 flex-1">
          <p className="text-[10.5px] font-semibold leading-tight text-[#FACC15]">
            {!status.installed
              ? "Equalizer APO no detectado"
              : "Falta enlazar voxboost.txt"}
          </p>
          <p className="mt-0.5 text-[9.5px] leading-snug text-neutral-300">
            {!status.installed
              ? "Instálalo para habilitar 101%–300% y filtros DSP."
              : "Añade Include: voxboost.txt en config.txt."}
          </p>
          {error && (
            <p className="mt-0.5 text-[9px] text-red-400">{error}</p>
          )}
          <div className="mt-1.5 flex items-center gap-1.5">
            {!status.installed ? (
              <button
                type="button"
                onClick={onDownload}
                className="flex cursor-pointer items-center gap-1 rounded-md bg-[#FACC15] px-2 py-1 text-[9.5px] font-semibold text-[#0A0A0A] hover:brightness-110"
              >
                <Download className="h-3 w-3" />
                Descargar
              </button>
            ) : (
              <button
                type="button"
                disabled={busy}
                onClick={onSetupInclude}
                className="flex cursor-pointer items-center gap-1 rounded-md bg-[#FACC15] px-2 py-1 text-[9.5px] font-semibold text-[#0A0A0A] hover:brightness-110 disabled:opacity-60"
              >
                <Link2 className="h-3 w-3" />
                {busy ? "Enlazando..." : "Configurar"}
              </button>
            )}
            <button
              type="button"
              onClick={onRefresh}
              title="Volver a comprobar Equalizer APO"
              className="flex cursor-pointer items-center gap-1 rounded-md border border-[#262626] bg-[#161616] px-1.5 py-1 text-[9.5px] text-neutral-300 hover:text-white"
            >
              <RefreshCw className="h-3 w-3" />
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
