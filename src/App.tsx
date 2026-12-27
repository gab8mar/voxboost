import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Volume2 } from "lucide-react";

export default function App() {
  const [version, setVersion] = useState<string>("...");

  useEffect(() => {
    invoke<string>("get_app_version")
      .then(setVersion)
      .catch(() => setVersion("0.1.0"));
  }, []);

  return (
    <main className="flex h-screen w-screen flex-col justify-between border border-[#262626] bg-[#0A0A0A] p-4">
      <header className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-[#161616] border border-[#262626] text-[#FACC15]">
            <Volume2 className="h-4 w-4" />
          </div>
          <div>
            <h1 className="text-sm font-semibold tracking-tight text-white">
              VoxBoost
            </h1>
            <p className="text-[11px] text-neutral-500">v{version}</p>
          </div>
        </div>
        <span className="rounded-full border border-[#262626] bg-[#161616] px-2 py-0.5 text-[10px] font-medium text-[#FACC15]">
          Fase 1
        </span>
      </header>

      <section className="rounded-xl border border-[#262626] bg-[#161616] p-4 text-center">
        <p className="text-sm font-medium text-neutral-200">
          VoxBoost — Fase 1 lista
        </p>
        <p className="mt-1 text-xs text-neutral-500">
          Estructura Tauri v2 + React + Tailwind inicializada correctamente.
        </p>
      </section>

      <footer className="flex items-center justify-between text-[11px] text-neutral-600">
        <span>0% – 300% Audio Boost</span>
        <span>AMOLED UI</span>
      </footer>
    </main>
  );
}
