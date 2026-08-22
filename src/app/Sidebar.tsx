import { Navigation } from "./Navigation";
import type { AppRoute } from "./routes";

type SidebarProps = {
  routes: readonly AppRoute[];
};

export function Sidebar({ routes }: SidebarProps) {
  return (
    <aside className="app-sidebar">
      <div className="brand-block">
        <div className="brand-name">ShortForge</div>
        <div className="brand-subtitle">Version 1</div>
      </div>
      <Navigation routes={routes} />
    </aside>
  );
}
