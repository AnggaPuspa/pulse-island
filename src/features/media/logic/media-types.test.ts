import { describe, expect, it } from "vitest";
import { emptyMediaSnapshot, mergeMediaSnapshot, type MediaSnapshot } from "./media-types";

const playing: MediaSnapshot = {
  title: "Lagu Satu",
  artist: "Pulse Uji",
  coverDataUrl: "data:image/png;base64,abc",
  playing: true,
  positionMs: 3000,
  durationMs: 20000,
  hasSession: true,
};

describe("merge media snapshot", () => {
  it("keeps the previous track when the next title is still empty", () => {
    const merged = mergeMediaSnapshot(playing, { ...playing, title: "", positionMs: 3400 });
    expect(merged.title).toBe("Lagu Satu");
    expect(merged.positionMs).toBe(3400);
  });

  it("clears the snapshot when no session remains", () => {
    expect(mergeMediaSnapshot(playing, emptyMediaSnapshot()).hasSession).toBe(false);
  });
});
