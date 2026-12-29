import type { NoticeItem } from "./types";

export function formatRelativeTime(timestampMs: number, nowMs: number): string {
  const diffSec = Math.max(0, Math.floor((nowMs - timestampMs) / 1000));
  if (diffSec < 60) return "Baru saja";
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin} mnt`;
  const diffHour = Math.floor(diffMin / 60);
  if (diffHour < 24) return `${diffHour} jam`;
  const diffDay = Math.floor(diffHour / 24);
  return `${diffDay} hr`;
}

export function unreadStack(items: readonly NoticeItem[], limit = 3): NoticeItem[] {
  const unread = items.filter((item) => !item.read);
  const seen = new Set<string>();
  const picked: NoticeItem[] = [];
  for (const item of unread) {
    if (seen.has(item.appId)) continue;
    seen.add(item.appId);
    picked.push(item);
    if (picked.length >= limit) break;
  }
  return picked.reverse();
}

export function appInitial(name: string): string {
  const trimmed = name.trim();
  return trimmed ? trimmed[0].toUpperCase() : "N";
}

export function accessStatusLabel(status: string): string {
  if (status === "allowed") return "Diizinkan";
  if (status === "denied") return "Ditolak";
  if (status === "unspecified") return "Belum diminta";
  return "Tidak tersedia";
}

export function ruleLabel(rule: string): string {
  if (rule === "silent") return "Senyap";
  if (rule === "ignore") return "Abaikan";
  return "Tampilkan";
}
