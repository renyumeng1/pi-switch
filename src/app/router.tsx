import {
  Link,
  Outlet,
  RouterProvider,
  createRootRoute,
  createRoute,
  createRouter,
} from '@tanstack/react-router';

import { AppShell } from './AppShell';
import { useLocale } from '../lib/i18n/LocaleContext';
import { GatewayPage } from '../features/gateway/GatewayPage';
import { McpPage } from '../features/mcp/McpPage';
import { ModelsPage } from '../features/models/ModelsPage';
import { OverviewPage } from '../features/overview/OverviewPage';
import { PackagesPage } from '../features/packages/PackagesPage';
import { PromptsPage } from '../features/prompts/PromptsPage';
import { SessionsPage } from '../features/sessions/SessionsPage';
import { SettingsPage } from '../features/settings/SettingsPage';
import { SkillsPage } from '../features/skills/SkillsPage';
import { SyncPage } from '../features/sync/SyncPage';
import { UsagePage } from '../features/usage/UsagePage';

function RootLayout() {
  return <Outlet />;
}

function NotFoundPage() {
  const { t } = useLocale();
  return (
    <div className="not-found" role="alert">
      <h1>{t('error.unknownRoute')}</h1>
      <Link to="/" className="button button-primary">
        {t('error.returnOverview')}
      </Link>
    </div>
  );
}

const rootRoute = createRootRoute({ component: RootLayout, notFoundComponent: NotFoundPage });
const shellRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: 'shell',
  component: AppShell,
});

const overviewRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: '/',
  component: OverviewPage,
});
const modelsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'models',
  component: ModelsPage,
});
const packagesRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'packages',
  component: PackagesPage,
});
const promptsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'prompts',
  component: PromptsPage,
});
const skillsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'skills',
  component: SkillsPage,
});
const mcpRoute = createRoute({ getParentRoute: () => shellRoute, path: 'mcp', component: McpPage });
const gatewayRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'gateway',
  component: GatewayPage,
});
const usageRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'usage',
  component: UsagePage,
});
const sessionsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'sessions',
  component: SessionsPage,
});
const syncRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'sync',
  component: SyncPage,
});
const settingsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: 'settings',
  component: SettingsPage,
});

const routeTree = rootRoute.addChildren([
  shellRoute.addChildren([
    overviewRoute,
    modelsRoute,
    packagesRoute,
    promptsRoute,
    skillsRoute,
    mcpRoute,
    gatewayRoute,
    usageRoute,
    sessionsRoute,
    syncRoute,
    settingsRoute,
  ]),
]);

export const router = createRouter({ routeTree, defaultPreload: 'intent' });

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}

export function AppRouter() {
  return <RouterProvider router={router} />;
}
