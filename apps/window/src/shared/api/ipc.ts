import {
  commands,
  events,
  type IpcError,
  type Result,
} from '@/shared/ipc/bindings';

export class IpcRequestError extends Error {
  readonly error: IpcError;

  constructor(error: IpcError) {
    super(error.message);
    this.name = "IpcRequestError";
    this.error = error;
  }
}

// Infallible commands (e.g. getSettings) resolve straight to the data,
// fallible ones resolve to a Result. Handle both shapes.
function isIpcResult(value: unknown): value is Result<unknown, IpcError> {
  if (typeof value !== "object" || value === null || !("status" in value)) {
    return false;
  }
  const status = (value as { status: unknown }).status;
  return (
    (status === "ok" && "data" in value) ||
    (status === "error" && "error" in value)
  );
}

export function unwrap<T>(request: Promise<Result<T, IpcError>>): Promise<T>;
export function unwrap<T>(request: Promise<T>): Promise<T>;
export async function unwrap(request: Promise<unknown>): Promise<unknown> {
  const result = await request;
  if (isIpcResult(result)) {
    if (result.status === "error") throw new IpcRequestError(result.error);
    return result.data;
  }
  return result;
}

export { commands, events };
