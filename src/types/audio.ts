export type PresetId = "normal" | "cinema" | "max_boost";

export interface AudioState {
  volume: number;
  muted: boolean;
  voiceClarity: boolean;
  limiterEnabled: boolean;
  activePreset: PresetId;
  autostart: boolean;
}

export interface ApoStatus {
  installed: boolean;
  installPath: string | null;
  configPath: string | null;
  voxboostIncluded: boolean;
}
