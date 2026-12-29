import { useEffect, useState } from "react";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../shared/design/typography/BodyText";
import { Heading } from "../../../shared/design/typography/Heading";
import type { NoticeItem, NoticesSnapshot } from "../types";
import { accessStatusLabel, appInitial, formatRelativeTime } from "../viewModel";

interface NoticesTabProps {
  snapshot: NoticesSnapshot;
  onRefresh: () => void;
  onRequestAccess: () => void;
  onOpenPrivacy: () => void;
  onMarkRead: (ids: string[]) => void;
  onRemove: (id: string) => void;
  onClear: () => void;
  onCopyOtp: (id: string) => void;
  onCopyBody: (body: string) => void;
  onAddToPlanner: (id: string, kind: "event" | "todo") => void;
}

export function NoticesTab(props: NoticesTabProps) {
  const { snapshot } = props;
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const nowMs = Date.now();

  useEffect(() => {
    props.onRefresh();
  }, []);

  const needsPermission = snapshot.access.status !== "allowed";

  return (
    <section className="pi-tab pi-notices-tab">
      <div className="pi-tab-header">
        <Heading>Notifikasi</Heading>
        {snapshot.items.length > 0 ? (
          <div className="pi-notice-header-actions">
            <button type="button" className="pi-chip-mini" onClick={() => props.onMarkRead([])}>
              Tandai baca
            </button>
            <button type="button" className="pi-chip-mini" onClick={props.onClear}>
              Hapus semua
            </button>
          </div>
        ) : null}
      </div>

      {needsPermission ? (
        <div className="pi-notice-banner">
          <div className="pi-caption">
            Akses notifikasi Windows: <strong>{accessStatusLabel(snapshot.access.status)}</strong>
          </div>
          <div className="pi-notice-header-actions">
            {snapshot.access.status === "unspecified" ? (
              <button type="button" className="pi-btn pi-btn-primary pi-btn-xs" onClick={props.onRequestAccess}>
                Izinkan
              </button>
            ) : null}
            <button type="button" className="pi-chip-mini" onClick={props.onOpenPrivacy}>
              Buka Pengaturan Windows
            </button>
          </div>
        </div>
      ) : null}

      {!snapshot.access.livePush && !needsPermission ? (
        <div className="pi-caption pi-text-tertiary">
          Mode baca saat panel dibuka (pemicu real-time tidak tersedia).
        </div>
      ) : null}

      {snapshot.items.length === 0 ? (
        <BodyText muted>Belum ada notifikasi baru.</BodyText>
      ) : (
        <ul className="pi-list pi-notice-list">
          {snapshot.items.map((item) => (
            <NoticeRow
              key={item.id}
              item={item}
              nowMs={nowMs}
              expanded={expandedId === item.id}
              copied={copiedId === item.id}
              onToggleExpand={() => setExpandedId((cur) => (cur === item.id ? null : item.id))}
              onMarkRead={() => props.onMarkRead([item.id])}
              onRemove={() => props.onRemove(item.id)}
              onCopyOtp={() => {
                props.onCopyOtp(item.id);
                setCopiedId(item.id);
                window.setTimeout(() => setCopiedId(null), 1200);
              }}
              onCopyBody={() => props.onCopyBody(item.body || item.title)}
              onAddTodo={() => props.onAddToPlanner(item.id, "todo")}
              onAddEvent={() => props.onAddToPlanner(item.id, "event")}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

function NoticeRow({
  item, nowMs, expanded, copied,
  onToggleExpand, onMarkRead, onRemove, onCopyOtp, onCopyBody, onAddTodo, onAddEvent,
}: {
  item: NoticeItem;
  nowMs: number;
  expanded: boolean;
  copied: boolean;
  onToggleExpand: () => void;
  onMarkRead: () => void;
  onRemove: () => void;
  onCopyOtp: () => void;
  onCopyBody: () => void;
  onAddTodo: () => void;
  onAddEvent: () => void;
}) {
  return (
    <li className={item.read ? "pi-notice-row" : "pi-notice-row pi-notice-row-unread"}>
      <button type="button" className="pi-notice-main" onClick={onToggleExpand}>
        {item.iconPng ? (
          <img src={item.iconPng} alt="" className="pi-notice-icon" />
        ) : (
          <span className="pi-notice-initial">{appInitial(item.appName)}</span>
        )}
        <div className="pi-notice-text">
          <div className="pi-notice-top">
            <span className="pi-caption pi-text-tertiary pi-ellipsis">{item.appName}</span>
            <span className="pi-caption pi-text-tertiary pi-tabular">
              {formatRelativeTime(item.receivedAt, nowMs)}
            </span>
          </div>
          <div className="pi-label-strong pi-ellipsis">{item.title || "(Tanpa judul)"}</div>
          {item.body ? (
            <div className={expanded ? "pi-caption pi-text-secondary" : "pi-caption pi-text-muted pi-clamp-2"}>
              {item.body}
            </div>
          ) : null}
        </div>
      </button>
      <div className="pi-notice-actions">
        {item.otp ? (
          <button type="button" className="pi-chip-mini pi-chip-mini-accent pi-tabular" onClick={onCopyOtp}>
            {copied ? "Tersalin" : `Salin kode ${item.otp}`}
          </button>
        ) : null}
        <button type="button" className="pi-icon-mini" title="Salin teks" aria-label="Salin teks" onClick={onCopyBody}>
          <AppIcon name="copy" size={14} />
        </button>
        <button type="button" className="pi-icon-mini" title="Tambah to-do" aria-label="Tambah to-do" onClick={onAddTodo}>
          <AppIcon name="plus" size={14} />
        </button>
        <button type="button" className="pi-icon-mini" title="Tambah event" aria-label="Tambah event" onClick={onAddEvent}>
          <AppIcon name="calendar" size={14} />
        </button>
        {!item.read ? (
          <button type="button" className="pi-icon-mini" title="Tandai dibaca" aria-label="Tandai dibaca" onClick={onMarkRead}>
            <AppIcon name="check" size={14} />
          </button>
        ) : null}
        <button type="button" className="pi-icon-mini" title="Hapus" aria-label="Hapus" onClick={onRemove}>
          <AppIcon name="trash" size={14} />
        </button>
      </div>
    </li>
  );
}
