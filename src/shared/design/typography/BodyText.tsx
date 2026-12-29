import type { ReactNode } from "react";

interface BodyTextProps {
  children: ReactNode;
  muted?: boolean;
  caption?: boolean;
  tabular?: boolean;
  className?: string;
}

export function BodyText({
  children,
  muted = false,
  caption = false,
  tabular = false,
  className,
}: BodyTextProps) {
  const classes = [
    caption ? "pi-caption" : "pi-body",
    muted ? "pi-text-muted" : "",
    tabular ? "pi-tabular" : "",
    className ?? "",
  ]
    .filter(Boolean)
    .join(" ");
  return <p className={classes}>{children}</p>;
}
