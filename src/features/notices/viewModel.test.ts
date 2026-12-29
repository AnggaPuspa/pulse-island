import { describe, expect, it } from "vitest";
import type { NoticeItem } from "./types";
import {
  accessStatusLabel,
  appInitial,
  countToday,
  filterNotices,
  formatRelativeTime,
  sourceLabel,
  unreadStack,
} from "./viewModel";

function makeNotice(
  id: string,
  appId: string,
  read = false,
  source: NoticeItem["source"] = "windows",
  receivedAt = 1000,
): NoticeItem {
  return { id, appId, appName: appId, title: id, body: "body", receivedAt, read, source };
}

describe("notices viewModel", () => {
  it("formats relative Indonesian timestamps", () => {
    expect(formatRelativeTime(10_000, 30_000)).toBe("Baru saja");
    expect(formatRelativeTime(0, 5 * 60_000)).toBe("5 mnt lalu");
    expect(formatRelativeTime(0, 3 * 3600_000)).toBe("3 jam lalu");
    expect(formatRelativeTime(0, 2 * 86400_000)).toBe("2 hr lalu");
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

  it("filters notices by source and unread flag and counts today", () => {
    const now = new Date(2026, 11, 29, 17, 0, 0).getTime();
    const todayTs = new Date(2026, 11, 29, 9, 0, 0).getTime();
    const yesterdayTs = new Date(2026, 11, 28, 22, 0, 0).getTime();
    const items = [
      makeNotice("1", "Mail", false, "windows", todayTs),
      makeNotice("2", "Claude", true, "agent", todayTs),
      makeNotice("3", "Cursor", false, "agent", yesterdayTs),
    ];
    expect(filterNotices(items, "apps", false).map((i) => i.id)).toEqual(["1"]);
    expect(filterNotices(items, "agents", false).map((i) => i.id)).toEqual(["2", "3"]);
    expect(filterNotices(items, "agents", true).map((i) => i.id)).toEqual(["3"]);
    expect(countToday(items, now)).toBe(2);
    expect(sourceLabel("agent")).toBe("Agent");
    expect(sourceLabel("windows")).toBe("Windows");
  });

  it("formats app initial and access labels", () => {
    expect(appInitial("outlook")).toBe("O");
    expect(appInitial("  ")).toBe("N");
    expect(accessStatusLabel("allowed")).toBe("Diizinkan");
    expect(accessStatusLabel("denied")).toBe("Ditolak");
    expect(accessStatusLabel("unspecified")).toBe("Belum diminta");
  });
});
