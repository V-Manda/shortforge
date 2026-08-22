import type { PropsWithChildren } from "react";

type ThemeProviderProps = PropsWithChildren;

export function ThemeProvider({ children }: ThemeProviderProps) {
  return <div data-theme="dark">{children}</div>;
}
