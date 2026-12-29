export interface MediaSnapshot {
  title: string;
  artist: string;
  coverDataUrl: string | null;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  hasSession: boolean;
}

export function emptyMediaSnapshot(): MediaSnapshot {
  return {
    title: "",
    artist: "",
    coverDataUrl: null,
    playing: false,
    positionMs: 0,
    durationMs: 0,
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
    return { ...previous, playing: incoming.playing, positionMs: incoming.positionMs };
  }
  return incoming;
}
