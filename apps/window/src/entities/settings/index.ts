export type {
  AccentColor,
  AppSettings,
  Language,
  ReleaseChannel,
  SettingsSnapshot,
  SurfaceTheme,
} from "@/shared/ipc/bindings";
export { useSettingsEvents } from "./model/events";
export { settingsQuery, useSettings, useUpdateSettings } from "./model/queries";
