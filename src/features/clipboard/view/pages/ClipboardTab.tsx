import { useMemo, useState } from "react";
import { IconButton } from "../../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { ClipboardItem, ClipboardKind } from "../../logic/clipboard-types";

type KindFilter = "all" | Extract<ClipboardKind, "text" | "link" | "code">;

const FILTERS: ReadonlyArray<{ id: KindFilter; label: string }> = [
  { id: "all", label: "Semua" },
  { id: "text", label: "Teks" },
  { id: "link", label: "Link" },
  { id: "code", label: "Kode" },
];

interface ClipboardTabProps {
  items: ClipboardItem[];
  paused: boolean;
  onPause: (paused: boolean) => void;
  onCopy: (item: ClipboardItem) => void;
  onSave: (item: ClipboardItem) => void;
  onDelete: (id: string) => void;
  onClear: () => void;
}

export function ClipboardTab({
  items,
  paused,
  onPause,
  onCopy,
  onSave,
  onDelete,
  onClear,
}: ClipboardTabProps) {
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<KindFilter>("all");
  const visible = useMemo(
    () =>
      items.filter((item) => {
        const matchesKind = filter === "all" || item.kind === filter;
        const matchesQuery = item.preview.toLowerCase().includes(query.toLowerCase());
        return matchesKind && matchesQuery;
      }),
    [filter, items, query],
  );
  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>Clipboard</Heading>
        <div className="pi-row">
          <button type="button" className="pi-chip-mini" onClick={() => onPause(!paused)}>
            {paused ? "Lanjut" : "Jeda"}
          </button>
          <button type="button" className="pi-chip-mini" onClick={onClear}>
            Bersihkan
          </button>
        </div>
      </div>
      <div className="pi-search-wrap">
        <AppIcon name="search" size={14} className="pi-search-icon" />
        <input
          className="pi-search-input"
          value={query}
          aria-label="Cari riwayat clipboard"
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Cari riwayat…"
        />
      </div>
      <div className="pi-segmented" role="group" aria-label="Filter jenis clipboard">
        {FILTERS.map((entry) => (
          <button
            key={entry.id}
            type="button"
            className={filter === entry.id ? "pi-seg-btn pi-seg-active" : "pi-seg-btn"}
            onClick={() => setFilter(entry.id)}
          >
            {entry.label}
          </button>
        ))}
      </div>
      {visible.length === 0 ? (
        <BodyText caption muted>Belum ada item yang cocok</BodyText>
      ) : (
        <ul className="pi-list">
          {visible.map((item) => (
            <ClipboardRow key={item.id} item={item} onCopy={onCopy} onSave={onSave} onDelete={onDelete} />
          ))}
        </ul>
      )}
    </section>
  );
}

function ClipboardRow({
  item,
  onCopy,
  onSave,
  onDelete,
}: {
  item: ClipboardItem;
  onCopy: (item: ClipboardItem) => void;
  onSave: (item: ClipboardItem) => void;
  onDelete: (id: string) => void;
}) {
  return (
    <li className="pi-clip-row">
      <button type="button" className="pi-clip-main" onClick={() => onCopy(item)}>
        <span className="pi-clip-meta">
          <span className="pi-kind-tag">{kindLabel(item.kind)}</span>
          <span className="pi-caption pi-text-tertiary pi-tabular">{formatRelative(item.createdAtMs)}</span>
        </span>
        {item.kind === "image" && item.payload.startsWith("data:image/") ? (
          <img src={item.payload} alt="Pratinjau gambar clipboard" className="pi-clip-thumb" />
        ) : (
          <span className="pi-clip-preview">{item.preview}</span>
        )}
      </button>
      <div className="pi-clip-actions">
        <IconButton label="Salin" size="panel" onClick={() => onCopy(item)}>
          <AppIcon name="copy" size={14} />
        </IconButton>
        {item.kind !== "image" ? (
          <IconButton label="Simpan ke Second Brain" size="panel" onClick={() => onSave(item)}>
            <AppIcon name="bookmark" size={14} />
          </IconButton>
        ) : null}
        <IconButton label="Hapus" size="panel" onClick={() => onDelete(item.id)}>
          <AppIcon name="trash" size={14} />
        </IconButton>
      </div>
    </li>
  );
}

function kindLabel(kind: ClipboardKind): string {
  if (kind === "link") return "Link";
  if (kind === "code") return "Kode";
  if (kind === "image") return "Gambar";
  return "Teks";
}

function formatRelative(createdAtMs: number): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - createdAtMs) / 1000));
  if (diffSec < 60) return "Baru saja";
  const minutes = Math.floor(diffSec / 60);
  if (minutes < 60) return `${minutes}m`;
  const hours = Math.floor(minutes / 60);
  return `${hours}j`;
}
