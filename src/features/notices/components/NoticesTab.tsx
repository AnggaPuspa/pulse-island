import { useEffect, useMemo, useState } from "react";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { NoticeAppRule } from "../../settings/logic/settings-types";
import type { NoticesSnapshot } from "../types";
import { accessStatusLabel, countToday, filterNotices, type NoticeFilter } from "../viewModel";
import { NoticeDetail } from "./NoticeDetail";
import { NoticeMasterPane } from "./NoticeMasterPane";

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
  const [filter, setFilter] = useState<NoticeFilter>("all");
  const [unreadOnly, setUnreadOnly] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [copiedOtpId, setCopiedOtpId] = useState<string | null>(null);
  const [copiedBodyId, setCopiedBodyId] = useState<string | null>(null);
  const [addedState, setAddedState] = useState<{ id: string; kind: "event" | "todo" } | null>(null);
  const [removeNote, setRemoveNote] = useState<string | null>(null);
  const nowMs = Date.now();

  useEffect(() => {
    props.onRefresh();
  }, []);

  const visibleItems = useMemo(
    () => filterNotices(snapshot.items, filter, unreadOnly),
    [snapshot.items, filter, unreadOnly],
  );
  const selected = useMemo(
    () => visibleItems.find((i) => i.id === selectedId) ?? visibleItems[0] ?? null,
    [visibleItems, selectedId],
  );
  const todayTotal = useMemo(() => countToday(snapshot.items, nowMs), [snapshot.items, nowMs]);
  const needsPermission = snapshot.access.status !== "allowed";
  const resetFilters = () => {
    setFilter("all");
    setUnreadOnly(false);
  };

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

  if (snapshot.items.length === 0) {
    return (
      <section className="pi-notices-shell">
        <div className="pi-notice-master-head">
          <div className="pi-notice-master-title">
            <span className="pi-notice-heading">Notifikasi</span>
            <span className="pi-caption pi-text-tertiary pi-tabular pi-nowrap">0 hari ini</span>
          </div>
          <button
            type="button"
            className="pi-icon-mini"
            title="Segarkan notifikasi"
            aria-label="Segarkan notifikasi"
            onClick={props.onRefresh}
          >
            <AppIcon name="rotate-ccw" size={14} />
          </button>
        </div>

        <div className="pi-notice-zero" role="status">
          <span className="pi-notice-empty-badge">
            <AppIcon name="bell" size={20} className="pi-text-secondary" />
          </span>
          <h3 className="pi-notice-zero-title">
            {needsPermission ? "Akses notifikasi belum aktif" : "Belum ada notifikasi"}
          </h3>
          <p className="pi-caption pi-text-tertiary pi-notice-zero-desc">
            {needsPermission
              ? `Status akses Windows: ${accessStatusLabel(snapshot.access.status)}. Izinkan akses agar notifikasi dan kode OTP masuk ke sini.`
              : "Semua beres. Notifikasi Windows, aktivitas agent, dan pengingat akan muncul di sini."}
          </p>
          {needsPermission ? (
            <div className="pi-notice-header-actions">
              {snapshot.access.status === "unspecified" ? (
                <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={props.onRequestAccess}>
                  Izinkan akses
                </button>
              ) : null}
              <button type="button" className="pi-chip-mini" onClick={props.onOpenPrivacy}>
                Buka Pengaturan Windows
              </button>
            </div>
          ) : null}
        </div>
      </section>
    );
  }

  return (
    <section className="pi-notices-shell">
      {needsPermission ? (
        <div className="pi-notice-banner">
          <span className="pi-caption">
            Akses notifikasi Windows: <strong>{accessStatusLabel(snapshot.access.status)}</strong>
          </span>
          <div className="pi-notice-header-actions">
            {snapshot.access.status === "unspecified" ? (
              <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={props.onRequestAccess}>
                Izinkan
              </button>
            ) : null}
            <button type="button" className="pi-chip-mini" onClick={props.onOpenPrivacy}>
              Pengaturan Windows
            </button>
          </div>
        </div>
      ) : null}

      {removeNote ? <div className="pi-caption pi-color-warning">{removeNote}</div> : null}

      <div className="pi-notice-split">
        <NoticeMasterPane
          items={visibleItems}
          todayTotal={todayTotal}
          nowMs={nowMs}
          selectedId={selected?.id ?? null}
          filter={filter}
          unreadOnly={unreadOnly}
          onSelect={setSelectedId}
          onFilter={setFilter}
          onToggleUnread={() => setUnreadOnly((v) => !v)}
          onResetFilters={resetFilters}
          onMarkAllRead={() => props.onMarkRead([])}
          onClearAll={props.onClear}
        />

        <NoticeDetail
          item={selected}
          isLatest={Boolean(selected && visibleItems[0]?.id === selected.id)}
          nowMs={nowMs}
          rule={selected ? (props.appRules?.[selected.appId] ?? "allow") : "allow"}
          copiedOtp={Boolean(selected && copiedOtpId === selected.id)}
          copiedBody={Boolean(selected && copiedBodyId === selected.id)}
          addedKind={selected && addedState?.id === selected.id ? addedState.kind : null}
          onMarkRead={() => selected && props.onMarkRead([selected.id])}
          onRemove={() => selected && handleRemove(selected.id)}
          onCopyOtp={() => {
            if (!selected) return;
            props.onCopyOtp(selected.id);
            setCopiedOtpId(selected.id);
            window.setTimeout(() => setCopiedOtpId(null), 1200);
          }}
          onCopyBody={() => {
            if (!selected) return;
            props.onCopyBody(selected.body || selected.title);
            setCopiedBodyId(selected.id);
            window.setTimeout(() => setCopiedBodyId(null), 1200);
          }}
          onAddToPlanner={(kind) => {
            if (!selected) return;
            props.onAddToPlanner(selected.id, kind);
            setAddedState({ id: selected.id, kind });
            window.setTimeout(() => setAddedState(null), 1600);
          }}
          onResetFilters={resetFilters}
          onOpenApp={selected && props.onOpenApp ? () => props.onOpenApp?.(selected.appId) : undefined}
          onCycleRule={selected && props.onSetAppRule ? (next) => props.onSetAppRule?.(selected.appId, next) : undefined}
        />
      </div>
    </section>
  );
}
