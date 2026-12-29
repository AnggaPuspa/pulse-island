export interface MediaSnapshot {
  title: string;
  artist: string;
  sourceApp?: string;
  coverDataUrl: string | null;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  playbackRate?: number;
  positionUpdatedAtMs?: number;
  hasSession: boolean;
}

export function emptyMediaSnapshot(): MediaSnapshot {
  return {
    title: "",
    artist: "",
    sourceApp: "",
    coverDataUrl: null,
    playing: false,
    positionMs: 0,
    durationMs: 0,
    playbackRate: 1,
    positionUpdatedAtMs: 0,
    hasSession: false,
  };
}

export function mergeMediaSnapshot(
  previous: MediaSnapshot,
  incoming: MediaSnapshot,
): MediaSnapshot {
  if (!incoming.hasSession) {
    return emptyMediaSnapshot();
  }
  if (!incoming.title && previous.hasSession) {
    return {
      ...previous,
      playing: incoming.playing,
      positionMs: incoming.positionMs,
      playbackRate: incoming.playbackRate ?? previous.playbackRate,
      positionUpdatedAtMs: incoming.positionUpdatedAtMs ?? previous.positionUpdatedAtMs,
    };
  }
  return incoming;
}

export function estimateMediaPositionMs(media: MediaSnapshot, nowMs: number): number {
  const base = Math.max(0, media.positionMs);
  const clamp = (value: number) =>
    media.durationMs > 0 ? Math.min(media.durationMs, Math.max(0, value)) : Math.max(0, value);
  if (!media.playing || !media.positionUpdatedAtMs || media.positionUpdatedAtMs <= 0) {
    return clamp(base);
  }
  const rawRate = media.playbackRate ?? 1;
  const rate = Number.isFinite(rawRate) && rawRate > 0 ? rawRate : 1;
  const elapsed = Math.max(0, nowMs - media.positionUpdatedAtMs);
  return clamp(base + Math.round(elapsed * rate));
}
