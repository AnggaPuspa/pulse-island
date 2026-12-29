import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { NoticeAppRule } from "../../settings/logic/settings-types";
import type { NoticeItem } from "../types";
import { appInitial, formatRelativeTime, ruleLabel, sourceLabel } from "../viewModel";

const NEXT_RULE: Record<NoticeAppRule, NoticeAppRule> = {
  allow: "silent",
  silent: "ignore",
  ignore: "allow",
};

interface NoticeDetailProps {
  item: NoticeItem | null;
  isLatest: boolean;
  nowMs: number;
  rule: NoticeAppRule;
  copiedOtp: boolean;
  copiedBody: boolean;
  addedKind: "event" | "todo" | null;
  onMarkRead: () => void;
  onRemove: () => void;
  onCopyOtp: () => void;
  onCopyBody: () => void;
  onAddToPlanner: (kind: "event" | "todo") => void;
  onResetFilters?: () => void;
  onOpenApp?: () => void;
  onCycleRule?: (next: NoticeAppRule) => void;
}

export function NoticeDetail(props: NoticeDetailProps) {
  const { item, isLatest, nowMs, rule } = props;
  if (!item) {
    return (
      <div className="pi-notice-detail pi-notice-detail-empty" role="status">
        <span className="pi-notice-empty-badge">
          <AppIcon name="bell" size={18} className="pi-text-secondary" />
        </span>
        <span className="pi-label-strong">Tidak ada yang cocok</span>
        <span className="pi-caption pi-text-tertiary">Ubah filter untuk melihat notifikasi lain.</span>
        {props.onResetFilters ? (
          <button type="button" className="pi-chip-mini" onClick={props.onResetFilters}>
            Reset filter
          </button>
        ) : null}
      </div>
    );
  }

  const nextRule = NEXT_RULE[rule];
  return (
    <div className="pi-notice-detail">
      <div className="pi-notice-detail-meta">
        <span className="pi-caption pi-text-tertiary">{isLatest ? "Terbaru" : "Detail"}</span>
        <span className="pi-caption pi-text-tertiary">{sourceLabel(item.source)}</span>
      </div>

      <div className="pi-notice-hero">
        {item.iconPng ? (
          <img src={item.iconPng} alt="" className="pi-notice-hero-icon" />
        ) : (
          <span className="pi-notice-hero-fallback">{appInitial(item.appName)}</span>
        )}
        <div className="pi-notice-hero-text">
          <span className="pi-caption pi-text-tertiary pi-ellipsis pi-tabular">
            {item.appName} · {formatRelativeTime(item.receivedAt, nowMs)}
          </span>
          <h3 className="pi-notice-hero-title">{item.title || "(Tanpa judul)"}</h3>
        </div>
      </div>

      <div className="pi-notice-body-scroll">
        {item.body ? (
          <p className="pi-notice-body-text">{item.body}</p>
        ) : (
          <p className="pi-caption pi-text-tertiary">Tidak ada isi tambahan.</p>
        )}
      </div>

      {item.otp ? (
        <div className="pi-notice-card">
          <div className="pi-notice-card-meta">
            <span className="pi-caption pi-text-tertiary">Kode verifikasi</span>
            <strong className="pi-tabular pi-notice-otp">{item.otp}</strong>
          </div>
          <button
            type="button"
            className="pi-chip-mini pi-chip-mini-accent"
            onClick={props.onCopyOtp}
          >
            {props.copiedOtp ? "Tersalin" : "Salin kode"}
          </button>
        </div>
      ) : (
        <div className="pi-notice-card">
          <div className="pi-notice-card-lead">
            <AppIcon name="calendar" size={16} className="pi-text-secondary" />
            <div className="pi-notice-card-meta">
              <span className="pi-label-strong">Simpan ke Planner</span>
              <span className="pi-caption pi-text-tertiary">
                {props.addedKind
                  ? `Ditambahkan sebagai ${props.addedKind === "event" ? "event" : "to-do"}`
                  : "Buat agenda atau to-do dari notifikasi ini"}
              </span>
            </div>
          </div>
          <div className="pi-notice-card-btns">
            <button type="button" className="pi-chip-mini" onClick={() => props.onAddToPlanner("todo")}>
              To-do
            </button>
            <button type="button" className="pi-chip-mini pi-chip-mini-accent" onClick={() => props.onAddToPlanner("event")}>
              Event
            </button>
          </div>
        </div>
      )}

      <div className="pi-notice-footer">
        <div className="pi-notice-footer-left">
          <button
            type="button"
            className="pi-notice-circle-btn"
            title="Hapus notifikasi"
            aria-label="Hapus notifikasi"
            onClick={props.onRemove}
          >
            <AppIcon name="trash" size={14} />
          </button>
          <button
            type="button"
            className="pi-notice-circle-btn"
            title={props.copiedBody ? "Tersalin" : "Salin isi"}
            aria-label="Salin isi"
            onClick={props.onCopyBody}
          >
            <AppIcon name={props.copiedBody ? "check" : "copy"} size={14} />
          </button>
          {!item.read ? (
            <button
              type="button"
              className="pi-notice-circle-btn"
              title="Tandai dibaca"
              aria-label="Tandai dibaca"
              onClick={props.onMarkRead}
            >
              <AppIcon name="check-circle" size={14} />
            </button>
          ) : null}
          {props.onCycleRule && item.appId ? (
            <button
              type="button"
              className="pi-chip-mini"
              title={`Ubah aturan ke ${ruleLabel(nextRule)}`}
              onClick={() => props.onCycleRule?.(nextRule)}
            >
              {ruleLabel(rule)}
            </button>
          ) : null}
        </div>
        {props.onOpenApp && item.appId ? (
          <button type="button" className="pi-notice-open-btn" onClick={props.onOpenApp}>
            Buka aplikasi
          </button>
        ) : null}
      </div>
    </div>
  );
}
