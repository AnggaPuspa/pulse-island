import { describe, expect, it } from "vitest";
import { classifyClipboardText } from "./clipboard-classify";
import { shouldSkipClipboardCapture } from "./clipboard-privacy-filter";

describe("clipboard privacy filter", () => {
  it("skips password manager exclude formats", () => {
    expect(
      shouldSkipClipboardCapture({
        text: "secret",
        imageBase64: null,
        formatNames: ["ExcludeClipboardContentFromMonitorProcessing", "UnicodeText"],
        historyFlag: null,
        cloudFlag: null,
      }),
    ).toBe(true);
  });

  it("skips CanIncludeInClipboardHistory = 0", () => {
    expect(
      shouldSkipClipboardCapture({
        text: "secret",
        imageBase64: null,
        formatNames: ["UnicodeText"],
        historyFlag: 0,
        cloudFlag: null,
      }),
    ).toBe(true);
  });

  it("records ordinary text and classifies links", () => {
    expect(
      shouldSkipClipboardCapture({
        text: "halo",
        imageBase64: null,
        formatNames: ["UnicodeText"],
        historyFlag: 1,
        cloudFlag: 1,
      }),
    ).toBe(false);
    expect(classifyClipboardText("https://example.com/a")).toBe("link");
  });
});
