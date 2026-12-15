import { createRouter } from "@tanstack/react-router";
import { routeTree } from "@/routeTree.gen";

import { queryClient } from "./query-client";

export const routerMain = createRouter({
  routeTree,
  context: { queryClient },
  defaultPreload: "intent",
  defaultPendingComponent: () => null,
  scrollRestoration: true,
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof routerMain;
  }
}
