export type PresetId = "normal" | "cinema" | "max_boost";

export interface AudioState {
  volume: number;
  muted: boolean;
  voiceClarity: boolean;
  limiterEnabled: boolean;
  activePreset: PresetId;
  autostart: boolean;
  mediaWatcher: boolean;
}

export interface ApoStatus {
  installed: boolean;
  installPath: string | null;
  configPath: string | null;
  voxboostIncluded: boolean;
  voxboostFilePath: string;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  releaseUrl: string;
  downloadUrl: string | null;
  notes: string;
}

export function calculatePreampDb(volume: number): number {
  if (volume <= 100) return 0;
  const v = Math.min(300, Math.max(101, volume));
  const raw = 0.1 + ((v - 101) / 199) * 17.9;
  return Math.round(raw * 10) / 10;
}
