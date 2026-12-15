import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export type SettingsTab = "general" | "appearance" | "about";

interface UiState {
  sidebarCollapsed: boolean;
  settingsTab: SettingsTab;
  toggleSidebar: () => void;
  setSettingsTab: (tab: SettingsTab) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      sidebarCollapsed: false,
      settingsTab: "general",
      toggleSidebar: () =>
        set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),
      setSettingsTab: (settingsTab) => set({ settingsTab }),
    }),
    { name: "median:ui" },
  ),
);
