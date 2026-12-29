import { describe, expect, it } from "vitest";
import { motionTokensForPreference } from "./motion-preference";

describe("motion preference", () => {
  it("keeps Fluent open curve when reduced motion is off", () => {
    expect(motionTokensForPreference(false)).toEqual({
      morphMs: "350ms",
      ease: "cubic-bezier(0.1, 0.9, 0.2, 1)",
    });
  });

  it("switches to a short fade without bounce when reduced motion is on", () => {
    expect(motionTokensForPreference(true)).toEqual({
      morphMs: "150ms",
      ease: "ease",
    });
  });
});
