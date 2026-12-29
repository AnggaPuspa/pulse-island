import { useEffect, useState } from "react";
import { BodyText } from "../../../shared/design/typography/BodyText";
import { Heading } from "../../../shared/design/typography/Heading";
import type { NoticeAppRule } from "../../settings/logic/settings-types";
import type { NoticesSnapshot } from "../types";
import { accessStatusLabel } from "../viewModel";
import { NoticeRow } from "./NoticeRow";

interface NoticesTabProps {
  snapshot: NoticesSnapshot;
  appRules?: Record<string, NoticeAppRule>;
  onRefresh: () => void;
  onRequestAccess: () => void;
  onOpenPrivacy: () => void;
  onOpenApp?: (appId: string) => void;
  onSetAppRule?: (appId: string, rule: NoticeAppRule) => void;
  onMarkRead: (ids: string[]) => void;
  onRemove: (id: string) => Promise<boolean | null> | void;
  onClear: () => void;
  onCopyOtp: (id: string) => void;
  onCopyBody: (body: string) => void;
  onAddToPlanner: (id: string, kind: "event" | "todo") => void;
}

export function NoticesTab(props: NoticesTabProps) {
  const { snapshot } = props;
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [removeNote, setRemoveNote] = useState<string | null>(null);
  const nowMs = Date.now();

  useEffect(() => {
    props.onRefresh();
  }, []);

  const needsPermission = snapshot.access.status !== "allowed";

  const handleRemove = (id: string) => {
    const res = props.onRemove(id);
    if (res && typeof (res as Promise<boolean | null>).then === "function") {
      void (res as Promise<boolean | null>).then((removedWin) => {
        if (removedWin === false) {
          setRemoveNote("Dihapus dari daftar, gagal menghapus dari Windows.");
          window.setTimeout(() => setRemoveNote(null), 3000);
        }
      });
    }
  };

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

      {removeNote ? <div className="pi-caption pi-color-warning">{removeNote}</div> : null}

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
              rule={props.appRules?.[item.appId] ?? "allow"}
              onToggleExpand={() => setExpandedId((cur) => (cur === item.id ? null : item.id))}
              onMarkRead={() => props.onMarkRead([item.id])}
              onRemove={() => handleRemove(item.id)}
              onCopyOtp={() => {
                props.onCopyOtp(item.id);
                setCopiedId(item.id);
                window.setTimeout(() => setCopiedId(null), 1200);
              }}
              onCopyBody={() => props.onCopyBody(item.body || item.title)}
              onAddTodo={() => props.onAddToPlanner(item.id, "todo")}
              onAddEvent={() => props.onAddToPlanner(item.id, "event")}
              onOpenApp={props.onOpenApp ? () => props.onOpenApp?.(item.appId) : undefined}
              onCycleRule={props.onSetAppRule ? (next) => props.onSetAppRule?.(item.appId, next) : undefined}
            />
          ))}
        </ul>
      )}
    </section>
  );
}
