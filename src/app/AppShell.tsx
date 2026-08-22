import { Layout } from "./Layout";
import { appRoutes } from "./routes";

export function AppShell() {
  return <Layout routes={appRoutes} />;
}
