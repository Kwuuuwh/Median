import { AppShell } from '@/app/layout/app-shell';
import type { RouterContext } from '@/app/router/context';
import { settingsQuery } from '@/entities/settings';
import { RootErrorComponent } from '@/shared/ui/error-component';
import {
  createRootRouteWithContext,
  Outlet,
} from '@tanstack/react-router';

export const Route = createRootRouteWithContext<RouterContext>()({
  loader: ({ context }) => context.queryClient.ensureQueryData(settingsQuery),
  component: () => (
    <AppShell>
      <Outlet />
    </AppShell>
  ),
  errorComponent: RootErrorComponent,
});
