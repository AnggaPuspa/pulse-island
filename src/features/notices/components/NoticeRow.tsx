import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { NoticeAppRule } from "../../settings/logic/settings-types";
import type { NoticeItem } from "../types";
import { appInitial, formatRelativeTime, ruleLabel } from "../viewModel";

const NEXT_RULE: Record<NoticeAppRule, NoticeAppRule> = {
  allow: "silent",
  silent: "ignore",
  ignore: "allow",
};

interface NoticeRowProps {
  item: NoticeItem;
  nowMs: number;
  expanded: boolean;
  copied: boolean;
  rule: NoticeAppRule;
  onToggleExpand: () => void;
  onMarkRead: () => void;
  onRemove: () => void;
  onCopyOtp: () => void;
  onCopyBody: () => void;
  onAddTodo: () => void;
  onAddEvent: () => void;
  onOpenApp?: () => void;
  onCycleRule?: (nextRule: NoticeAppRule) => void;
}

export function NoticeRow(props: NoticeRowProps) {
  const { item, nowMs, expanded, copied, rule } = props;
  const nextRule = NEXT_RULE[rule];
  return (
    <li className={item.read ? "pi-notice-row" : "pi-notice-row pi-notice-row-unread"}>
      <button type="button" className="pi-notice-main" onClick={props.onToggleExpand}>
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
          <button type="button" className="pi-chip-mini pi-chip-mini-accent pi-tabular" onClick={props.onCopyOtp}>
            {copied ? "Tersalin" : `Salin kode ${item.otp}`}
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
        {props.onOpenApp && item.appId ? (
          <button
            type="button"
            className="pi-icon-mini"
            title="Buka aplikasi"
            aria-label="Buka aplikasi"
            onClick={props.onOpenApp}
          >
            <AppIcon name="external-link" size={14} />
          </button>
        ) : null}
        <button type="button" className="pi-icon-mini" title="Salin teks" aria-label="Salin teks" onClick={props.onCopyBody}>
          <AppIcon name="copy" size={14} />
        </button>
        <button type="button" className="pi-icon-mini" title="Tambah to-do" aria-label="Tambah to-do" onClick={props.onAddTodo}>
          <AppIcon name="plus" size={14} />
        </button>
        <button type="button" className="pi-icon-mini" title="Tambah event" aria-label="Tambah event" onClick={props.onAddEvent}>
          <AppIcon name="calendar" size={14} />
        </button>
        {!item.read ? (
          <button type="button" className="pi-icon-mini" title="Tandai dibaca" aria-label="Tandai dibaca" onClick={props.onMarkRead}>
            <AppIcon name="check" size={14} />
          </button>
        ) : null}
        <button type="button" className="pi-icon-mini" title="Hapus" aria-label="Hapus" onClick={props.onRemove}>
          <AppIcon name="trash" size={14} />
        </button>
      </div>
    </li>
  );
}
