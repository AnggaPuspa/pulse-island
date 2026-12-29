import type { ReactNode } from "react";

interface HeadingProps {
  children: ReactNode;
}

export function Heading({ children }: HeadingProps) {
  return <h2 className="pi-heading">{children}</h2>;
}
