import "@/style.css";

import { StrictMode } from "react";

import { createRoot } from "react-dom/client";

import { AppProviders } from "@/app/providers";
import { queryClient } from "@/app/router/query-client";
import { routerMain } from "@/app/router/router-main";
import { settingsQuery } from "@/entities/settings";
import { commands } from "@/shared/api/ipc";
import { RouterProvider } from "@tanstack/react-router";

async function bootstrap(): Promise<void> {
  await queryClient
    .query({ ...settingsQuery, staleTime: "static" })
    .catch(() => undefined);

  const root = document.getElementById("root");
  if (!root) throw new Error("index.html has no #root");

  createRoot(root).render(
    <StrictMode>
      <AppProviders>
        <RouterProvider router={routerMain} />
      </AppProviders>
    </StrictMode>,
  );

  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      void commands.mainReady();
    });
  });
}

void bootstrap();
