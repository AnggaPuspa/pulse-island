import { useEffect, useState } from "react";
import { IconButton } from "../../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import { estimateMediaPositionMs, type MediaSnapshot } from "../../logic/media-types";

interface MusicTabProps {
  media: MediaSnapshot;
  onPrev: () => void;
  onToggle: () => void;
  onNext: () => void;
}

export function MusicTab({ media, onPrev, onToggle, onNext }: MusicTabProps) {
  const [nowMs, setNowMs] = useState(() => Date.now());
  const shouldTick = media.hasSession && media.playing && media.durationMs > 0;

  useEffect(() => {
    if (!shouldTick) return undefined;
    setNowMs(Date.now());
    const id = window.setInterval(() => setNowMs(Date.now()), 500);
    return () => window.clearInterval(id);
  }, [shouldTick, media.positionMs, media.positionUpdatedAtMs, media.playbackRate]);

  if (!media.hasSession) {
    return (
      <section className="pi-tab pi-tab-centered">
        <Heading>Musik</Heading>
        <BodyText muted>Tidak ada musik yang diputar</BodyText>
      </section>
    );
  }
  const hasDuration = media.durationMs > 0;
  const positionMs = estimateMediaPositionMs(media, nowMs);
  const progress = hasDuration ? Math.min(100, (positionMs / media.durationMs) * 100) : 0;
  const trackKey = `${media.title}|${media.artist}`;
  return (
    <section className="pi-tab">
      <div className="pi-music-head" key={trackKey}>
        {media.coverDataUrl ? (
          <img src={media.coverDataUrl} alt="" className="pi-cover" />
        ) : (
          <div className="pi-cover pi-cover-fallback" aria-hidden="true">
            <AppIcon name="music" size={20} />
          </div>
        )}
        <div className="pi-music-meta">
          <div className="pi-music-title">{media.title || "Tanpa judul"}</div>
          <BodyText caption muted className="pi-ellipsis">
            {[media.artist || "Artis tidak diketahui", media.sourceApp].filter(Boolean).join(" · ")}
          </BodyText>
          {hasDuration ? (
            <div className="pi-music-progress">
              <div className="pi-progress" aria-hidden="true">
                <span style={{ width: `${progress}%` }} />
              </div>
              <div className="pi-music-times pi-tabular">
                <span>{formatClock(positionMs)}</span>
                <span>{formatClock(media.durationMs)}</span>
              </div>
            </div>
          ) : null}
        </div>
      </div>
      <div className="pi-music-controls">
        <IconButton label="Sebelumnya" size="dock" onClick={onPrev}>
          <AppIcon name="skip-back" size={18} />
        </IconButton>
        <IconButton label={media.playing ? "Jeda" : "Putar"} size="play" onClick={onToggle}>
          <AppIcon name={media.playing ? "pause" : "play"} size={18} />
        </IconButton>
        <IconButton label="Berikutnya" size="dock" onClick={onNext}>
          <AppIcon name="skip-forward" size={18} />
        </IconButton>
      </div>
    </section>
  );
}

function formatClock(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}
