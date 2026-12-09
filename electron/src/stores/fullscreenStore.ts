import { create } from "zustand";

// Gemeinsamer Vollbild-Zustand: Der Knopf in der Topbar schaltet ihn,
// das SidebarLayout blendet im Vollbild die Maschinenliste links aus.
export type FullscreenStore = {
  isFullscreen: boolean;
  initialized: boolean;
  setFullscreen: (value: boolean) => void;
  initFromEnvironment: () => Promise<void>;
};

export const useFullscreenStore = create<FullscreenStore>((set, get) => ({
  isFullscreen: false,
  initialized: false,
  setFullscreen: (value) => {
    window.electronWindow.fullscreen(value);
    set({ isFullscreen: value, initialized: true });
  },
  // Auf QiTechOS startet das Fenster im Vollbild
  initFromEnvironment: async () => {
    if (get().initialized) return;
    set({ initialized: true });
    const envInfo = await window.environment.getInfo();
    set({ isFullscreen: !!envInfo.qitechOs });
  },
}));
