import { describe, expect, it } from "vitest";
import type { NoticeItem } from "./types";
import { accessStatusLabel, appInitial, formatRelativeTime, unreadStack } from "./viewModel";

function makeNotice(id: string, appId: string, read = false): NoticeItem {
  return {
    id,
    appId,
    appName: appId,
    title: id,
    body: "body",
    receivedAt: 1000,
    read,
    source: "windows",
  };
}

describe("notices viewModel", () => {
  it("formats relative Indonesian timestamps", () => {
    expect(formatRelativeTime(10_000, 30_000)).toBe("Baru saja");
    expect(formatRelativeTime(0, 5 * 60_000)).toBe("5 mnt");
    expect(formatRelativeTime(0, 3 * 3600_000)).toBe("3 jam");
    expect(formatRelativeTime(0, 2 * 86400_000)).toBe("2 hr");
  });

  it("stacks up to 3 distinct unread apps newest on the right", () => {
    const items = [
      makeNotice("1", "Mail"),
      makeNotice("2", "Mail"),
      makeNotice("3", "Chat"),
      makeNotice("4", "ReadApp", true),
      makeNotice("5", "Git"),
      makeNotice("6", "Extra"),
    ];
    expect(unreadStack(items, 3).map((i) => i.appId)).toEqual(["Git", "Chat", "Mail"]);
  });

  it("formats app initial and access labels", () => {
    expect(appInitial("outlook")).toBe("O");
    expect(appInitial("  ")).toBe("N");
    expect(accessStatusLabel("allowed")).toBe("Diizinkan");
    expect(accessStatusLabel("denied")).toBe("Ditolak");
    expect(accessStatusLabel("unspecified")).toBe("Belum diminta");
  });
});
