import type { AppSettings } from "@/shared/ipc/bindings";

export function applyAppearance(settings: AppSettings): void {
  const root = document.documentElement;
  root.dataset.accent = settings.accent;
  root.dataset.surface = settings.surface;
}
