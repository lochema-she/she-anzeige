import { beforeEach, describe, expect, it, vi } from "vitest";
import { useFullscreenStore } from "@/stores/fullscreenStore";

describe("fullscreenStore", () => {
  const fullscreen = vi.fn();
  const getInfo = vi.fn();

  beforeEach(() => {
    fullscreen.mockReset();
    getInfo.mockReset();
    Object.assign(window, {
      electronWindow: { fullscreen },
      environment: { getInfo },
    });
    useFullscreenStore.setState({ isFullscreen: false, initialized: false });
  });

  it("schaltet das Fenster und den Zustand gemeinsam", () => {
    useFullscreenStore.getState().setFullscreen(true);
    expect(fullscreen).toHaveBeenCalledWith(true);
    expect(useFullscreenStore.getState().isFullscreen).toBe(true);

    useFullscreenStore.getState().setFullscreen(false);
    expect(fullscreen).toHaveBeenLastCalledWith(false);
    expect(useFullscreenStore.getState().isFullscreen).toBe(false);
  });

  it("startet auf QiTechOS im Vollbild, nur einmal", async () => {
    getInfo.mockResolvedValue({ qitechOs: true });
    await useFullscreenStore.getState().initFromEnvironment();
    expect(useFullscreenStore.getState().isFullscreen).toBe(true);

    // Ein weiterer Knopf (z. B. nach Seitenwechsel) setzt nichts zurück
    useFullscreenStore.getState().setFullscreen(false);
    await useFullscreenStore.getState().initFromEnvironment();
    expect(getInfo).toHaveBeenCalledTimes(1);
    expect(useFullscreenStore.getState().isFullscreen).toBe(false);
  });

  it("startet ausserhalb von QiTechOS ohne Vollbild", async () => {
    getInfo.mockResolvedValue({ qitechOs: false });
    await useFullscreenStore.getState().initFromEnvironment();
    expect(useFullscreenStore.getState().isFullscreen).toBe(false);
  });
});
