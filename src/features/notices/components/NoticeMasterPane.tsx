import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { NoticeItem } from "../types";
import type { NoticeFilter } from "../viewModel";
import { NoticeRow } from "./NoticeRow";

const FILTERS: ReadonlyArray<{ id: NoticeFilter; label: string }> = [
  { id: "all", label: "Semua" },
  { id: "apps", label: "Apps" },
  { id: "agents", label: "AI" },
];

interface NoticeMasterPaneProps {
  items: NoticeItem[];
  todayTotal: number;
  nowMs: number;
  selectedId: string | null;
  filter: NoticeFilter;
  unreadOnly: boolean;
  onSelect: (id: string) => void;
  onFilter: (filter: NoticeFilter) => void;
  onToggleUnread: () => void;
  onResetFilters: () => void;
  onMarkAllRead: () => void;
  onClearAll: () => void;
}

export function NoticeMasterPane(props: NoticeMasterPaneProps) {
  return (
    <div className="pi-notice-master">
      <div className="pi-notice-master-head">
        <div className="pi-notice-master-title">
          <span className="pi-notice-heading">Notifikasi</span>
          <span className="pi-caption pi-text-tertiary pi-tabular pi-nowrap">
            {props.todayTotal} hari ini
          </span>
        </div>
        <div className="pi-notice-header-actions">
          <button
            type="button"
            className="pi-icon-mini"
            title="Tandai semua dibaca"
            aria-label="Tandai semua dibaca"
            onClick={props.onMarkAllRead}
          >
            <AppIcon name="check" size={14} />
          </button>
          <button
            type="button"
            className="pi-icon-mini"
            title="Hapus semua"
            aria-label="Hapus semua"
            onClick={props.onClearAll}
          >
            <AppIcon name="trash" size={14} />
          </button>
        </div>
      </div>

      <div className="pi-notice-filter-bar">
        <div className="pi-notice-filters" role="tablist" aria-label="Filter notifikasi">
          {FILTERS.map((f) => (
            <button
              key={f.id}
              type="button"
              role="tab"
              aria-selected={props.filter === f.id}
              className={props.filter === f.id ? "pi-notice-pill pi-notice-pill-active" : "pi-notice-pill"}
              onClick={() => props.onFilter(f.id)}
            >
              {f.label}
            </button>
          ))}
        </div>
        <button
          type="button"
          className={
            props.unreadOnly
              ? "pi-notice-unread-btn pi-notice-unread-btn-active"
              : "pi-notice-unread-btn"
          }
          aria-pressed={props.unreadOnly}
          title="Hanya yang belum dibaca"
          aria-label="Hanya yang belum dibaca"
          onClick={props.onToggleUnread}
        >
          Baru
        </button>
      </div>

      {props.items.length === 0 ? (
        <div className="pi-notice-list-empty" role="status">
          <span className="pi-caption pi-text-tertiary">
            {props.unreadOnly ? "Semua notifikasi sudah dibaca." : "Tidak ada notifikasi di filter ini."}
          </span>
          <button type="button" className="pi-chip-mini" onClick={props.onResetFilters}>
            Tampilkan semua
          </button>
        </div>
      ) : (
        <ul className="pi-list pi-notice-master-list">
          {props.items.map((item) => (
            <NoticeRow
              key={item.id}
              item={item}
              nowMs={props.nowMs}
              selected={props.selectedId === item.id}
              onSelect={() => props.onSelect(item.id)}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
