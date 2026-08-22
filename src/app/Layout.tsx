import { HashRouter, Route, Routes } from "react-router-dom";
import { Sidebar } from "./Sidebar";
import { TopBar } from "./TopBar";
import type { AppRoute } from "./routes";
import { ProjectDetailRoute } from "../features/projects/detail";

type LayoutProps = {
  routes: readonly AppRoute[];
};

export function Layout({ routes }: LayoutProps) {
  return (
    <HashRouter>
      <div className="app-shell">
        <Sidebar routes={routes} />

        <section className="app-main">
          <TopBar />
          <main className="app-content">
            <Routes>
              <Route path="/projects/:id" element={<ProjectDetailRoute />} />
              {routes.map((route) => (
                <Route key={route.path} path={route.path} element={route.element} />
              ))}
            </Routes>
          </main>
        </section>
      </div>
    </HashRouter>
  );
}
