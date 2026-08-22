import { NavLink } from "react-router-dom";
import type { AppRoute } from "./routes";

type NavigationProps = {
  routes: readonly AppRoute[];
};

export function Navigation({ routes }: NavigationProps) {
  return (
    <nav aria-label="Primary" className="app-navigation">
      {routes.map((route) => (
        <NavLink key={route.path} to={route.path} className="app-nav-link">
          {route.label}
        </NavLink>
      ))}
    </nav>
  );
}