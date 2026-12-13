import { QueryClient } from "@tanstack/react-query";

import { IpcRequestError } from "@/shared/api/ipc";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: (failureCount, error) =>
        error instanceof IpcRequestError ? false : failureCount < 2,
      refetchOnWindowFocus: false,
      refetchOnReconnect: false,
    },
  },
});
