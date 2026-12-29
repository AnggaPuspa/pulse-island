import type { ButtonHTMLAttributes, ReactNode } from "react";

export type IconButtonSize = "peek" | "panel" | "dock" | "play";

interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  label: string;
  size?: IconButtonSize;
  active?: boolean;
  children: ReactNode;
}

export function IconButton({
  label,
  size = "panel",
  active = false,
  children,
  className,
  ...rest
}: IconButtonProps) {
  const classes = [
    "pi-icon-btn",
    `pi-icon-btn-${size}`,
    active ? "pi-icon-btn-active" : "",
    className ?? "",
  ]
    .filter(Boolean)
    .join(" ");
  return (
    <button type="button" className={classes} aria-label={label} title={label} {...rest}>
      {children}
    </button>
  );
}
