import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { NoticeItem } from "../types";
import { appInitial } from "../viewModel";

interface NoticePillToastProps {
  item: NoticeItem;
  showAppIcon: boolean;
  onClick: () => void;
  onDismiss: () => void;
}

export function NoticePillToast({ item, showAppIcon, onClick, onDismiss }: NoticePillToastProps) {
  return (
    <div className="pi-notice-toast" role="status">
      <button type="button" className="pi-notice-toast-body" onClick={onClick}>
        {showAppIcon && item.iconPng ? (
          <img src={item.iconPng} alt="" className="pi-notice-icon-sm" />
        ) : showAppIcon ? (
          <span className="pi-notice-initial-sm">{appInitial(item.appName)}</span>
        ) : (
          <AppIcon name="bell" size={14} className="pi-color-accent" />
        )}
        <span className="pi-notice-toast-text">
          <span className="pi-label-strong pi-ellipsis">{item.title || item.appName}</span>
          {item.body ? <span className="pi-caption pi-text-muted pi-ellipsis">{item.body}</span> : null}
        </span>
      </button>
      <button
        type="button"
        className="pi-icon-mini"
        aria-label="Tutup notifikasi"
        onClick={(ev) => {
          ev.stopPropagation();
          onDismiss();
        }}
      >
        <AppIcon name="x" size={14} />
      </button>
    </div>
  );
}
