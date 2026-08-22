import { AboutRoute } from "../features/about";
import { AssetsRoute } from "../features/assets";
import { DashboardRoute } from "../features/dashboard";
import { ProjectsRoute } from "../features/projects";
import { QueueRoute } from "../features/queue";
import { SettingsRoute } from "../features/settings";
import type { ReactElement } from "react";

export const appRoutes = [
  { path: "/", label: "Dashboard", element: <DashboardRoute /> },
  { path: "/projects", label: "Projects", element: <ProjectsRoute /> },
  { path: "/assets", label: "Assets", element: <AssetsRoute /> },
  { path: "/queue", label: "Queue", element: <QueueRoute /> },
  { path: "/settings", label: "Settings", element: <SettingsRoute /> },
  { path: "/about", label: "About", element: <AboutRoute /> },
] as const;

export type AppRoute = {
  path: string;
  label: string;
  element: ReactElement;
};
