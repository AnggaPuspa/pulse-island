import { useState, type MouseEvent } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import type { NoticeItem } from "../../../notices/types";
import { appInitial } from "../../../notices/viewModel";

interface CompactIncomingCallCardProps {
  item: NoticeItem;
  showAppIcon: boolean;
  onOpenApp: () => void;
  onDecline: () => void;
}

export function CompactIncomingCallCard({
  item,
  showAppIcon,
  onOpenApp,
  onDecline,
}: CompactIncomingCallCardProps) {
  const caller = item.title || item.appName;
  return (
    <div className="pi-compact-call pi-capsule" role="alert" onClick={stopOnly}>
      <div className="pi-call-main" onClick={stopThen(onOpenApp)}>
        <span className="pi-call-avatar-wrap">
          <span className="pi-call-avatar-ring" aria-hidden="true" />
          <NoticeAvatar item={item} showAppIcon={showAppIcon} className="pi-call-avatar" size={18} />
        </span>
        <span className="pi-call-text">
          <span className="pi-call-caller pi-ellipsis">{caller}</span>
          <span className="pi-call-meta pi-ellipsis">
            <AppIcon name="phone-incoming" size={14} className="pi-color-done" />
            <span>Panggilan masuk · {item.appName}</span>
          </span>
        </span>
      </div>
      <div className="pi-call-actions">
        <button
          type="button"
          className="pi-call-btn pi-call-btn-decline"
          aria-label="Abaikan panggilan"
          title="Abaikan"
          onClick={stopThen(onDecline)}
        >
          <AppIcon name="phone-off" size={16} />
        </button>
        <button
          type="button"
          className="pi-call-btn pi-call-btn-open"
          aria-label={`Buka ${item.appName}`}
          title={`Buka ${item.appName}`}
          onClick={stopThen(onOpenApp)}
        >
          <AppIcon name="phone" size={16} />
        </button>
      </div>
    </div>
  );
}

interface CompactRichToastProps {
  item: NoticeItem;
  showAppIcon: boolean;
  onOpen: () => void;
  onDismiss: () => void;
  onHoverChange?: (hovered: boolean) => void;
  onCopyOtp?: (id: string) => void;
  onOpenApp?: (appId: string) => void;
  onMarkRead?: (id: string) => void;
}

export function CompactRichToast({
  item,
  showAppIcon,
  onOpen,
  onDismiss,
  onHoverChange,
  onCopyOtp,
  onOpenApp,
  onMarkRead,
}: CompactRichToastProps) {
  const [copied, setCopied] = useState(false);
  const title = item.title || item.appName;
  const showAppLabel = Boolean(item.title && item.appName && item.title !== item.appName);
  const canOpenApp = item.source === "windows" && Boolean(item.appId) && Boolean(onOpenApp);

  const handleCopyOtp = () => {
    onCopyOtp?.(item.id);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1200);
  };

  return (
    <div
      className="pi-compact-toast pi-capsule"
      role="status"
      onPointerEnter={() => onHoverChange?.(true)}
      onPointerLeave={() => onHoverChange?.(false)}
    >
      <button type="button" className="pi-compact-toast-main" onClick={stopThen(onOpen)}>
        <NoticeAvatar item={item} showAppIcon={showAppIcon} className="pi-toast-avatar" size={16} />
        <span className="pi-compact-toast-text">
          <span className="pi-toast-head">
            <span className="pi-toast-title pi-ellipsis">{title}</span>
            {showAppLabel ? <span className="pi-toast-app pi-ellipsis">{item.appName}</span> : null}
          </span>
          {item.body ? <span className="pi-toast-body">{item.body}</span> : null}
        </span>
      </button>
      <div className="pi-toast-actions">
        {item.otp && onCopyOtp ? (
          <button
            type="button"
            className="pi-chip-mini pi-chip-mini-accent pi-tabular"
            onClick={stopThen(handleCopyOtp)}
          >
            {copied ? "Tersalin" : `Salin ${item.otp}`}
          </button>
        ) : null}
        {canOpenApp ? (
          <button
            type="button"
            className="pi-icon-mini"
            aria-label="Buka aplikasi"
            title="Buka aplikasi"
            onClick={stopThen(() => {
              onOpenApp?.(item.appId);
              onDismiss();
            })}
          >
            <AppIcon name="external-link" size={14} />
          </button>
        ) : null}
        {onMarkRead ? (
          <button
            type="button"
            className="pi-icon-mini"
            aria-label="Tandai dibaca"
            title="Tandai dibaca"
            onClick={stopThen(() => {
              onMarkRead(item.id);
              onDismiss();
            })}
          >
            <AppIcon name="check" size={14} />
          </button>
        ) : null}
        <button
          type="button"
          className="pi-icon-mini"
          aria-label="Tutup notifikasi"
          title="Tutup"
          onClick={stopThen(onDismiss)}
        >
          <AppIcon name="x" size={14} />
        </button>
      </div>
    </div>
  );
}

function NoticeAvatar({
  item,
  showAppIcon,
  className,
  size,
}: {
  item: NoticeItem;
  showAppIcon: boolean;
  className: string;
  size: 16 | 18;
}) {
  if (showAppIcon && item.iconPng) {
    return <img src={item.iconPng} alt="" className={className} />;
  }
  if (showAppIcon) {
    return <span className={`${className} pi-avatar-initial`}>{appInitial(item.appName)}</span>;
  }
  return (
    <span className={`${className} pi-avatar-initial`}>
      <AppIcon name="bell" size={size} className="pi-color-accent" />
    </span>
  );
}

function stopOnly(event: MouseEvent<HTMLElement>) {
  event.stopPropagation();
}

function stopThen(action?: () => void) {
  return (event: MouseEvent<HTMLButtonElement | HTMLDivElement>) => {
    event.stopPropagation();
    action?.();
  };
}
