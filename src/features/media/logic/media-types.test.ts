import { describe, expect, it } from "vitest";
import {
  emptyMediaSnapshot,
  estimateMediaPositionMs,
  mergeMediaSnapshot,
  type MediaSnapshot,
} from "./media-types";

const playing: MediaSnapshot = {
  title: "Lagu Satu",
  artist: "Pulse Uji",
  coverDataUrl: "data:image/png;base64,abc",
  playing: true,
  positionMs: 3000,
  durationMs: 20000,
  playbackRate: 1,
  positionUpdatedAtMs: 100_000,
  hasSession: true,
};

describe("merge media snapshot", () => {
  it("keeps the previous track when the next title is still empty", () => {
    const merged = mergeMediaSnapshot(playing, { ...playing, title: "", positionMs: 3400 });
    expect(merged.title).toBe("Lagu Satu");
    expect(merged.positionMs).toBe(3400);
    expect(merged.positionUpdatedAtMs).toBe(100_000);
  });

  it("clears the snapshot when no session remains", () => {
    expect(mergeMediaSnapshot(playing, emptyMediaSnapshot()).hasSession).toBe(false);
  });
});

describe("estimate media position", () => {
  it("advances elapsed time at 1x and 1.5x playback rate and clamps at duration", () => {
    expect(estimateMediaPositionMs(playing, 105_000)).toBe(8000);
    expect(estimateMediaPositionMs({ ...playing, playbackRate: 1.5 }, 104_000)).toBe(9000);
    expect(estimateMediaPositionMs(playing, 200_000)).toBe(20000);
  });

  it("stays frozen when paused or without an anchor timestamp", () => {
    expect(estimateMediaPositionMs({ ...playing, playing: false }, 110_000)).toBe(3000);
    expect(estimateMediaPositionMs({ ...playing, positionUpdatedAtMs: 0 }, 110_000)).toBe(3000);
  });
});
