import type { NoticeItem } from "../types";
import { appInitial, formatRelativeTime } from "../viewModel";

interface NoticeRowProps {
  item: NoticeItem;
  nowMs: number;
  selected: boolean;
  onSelect: () => void;
}

export function NoticeRow({ item, nowMs, selected, onSelect }: NoticeRowProps) {
  return (
    <li>
      <button
        type="button"
        className={selected ? "pi-notice-item pi-notice-item-selected" : "pi-notice-item"}
        onClick={onSelect}
        aria-current={selected ? "true" : undefined}
      >
        <span className="pi-notice-avatar-wrap">
          {item.iconPng ? (
            <img src={item.iconPng} alt="" className="pi-notice-avatar" />
          ) : (
            <span className="pi-notice-avatar-fallback">{appInitial(item.appName)}</span>
          )}
          {!item.read ? <span className="pi-notice-unread-dot" aria-label="Belum dibaca" /> : null}
        </span>
        <span className="pi-notice-item-text">
          <span className="pi-notice-item-head">
            <span className="pi-notice-item-title pi-ellipsis">{item.title || item.appName}</span>
            <span className="pi-caption pi-text-tertiary pi-tabular pi-notice-time">
              {formatRelativeTime(item.receivedAt, nowMs)}
            </span>
          </span>
          <span className="pi-caption pi-text-secondary pi-ellipsis">
            {item.body || item.appName}
          </span>
        </span>
      </button>
    </li>
  );
}
