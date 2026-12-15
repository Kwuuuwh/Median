import type { TranslationKey } from "@/shared/i18n/dict";
import type { IpcErrorCode } from "@/shared/ipc/bindings";

const codeToDictKey: Record<IpcErrorCode, TranslationKey> = {
  internal: "errors.internal",
  settingsInvalid: "errors.settingsInvalid",
  update: "errors.update",
  data: "errors.data",
};

export function errorMessageKey(code: IpcErrorCode): TranslationKey {
  return codeToDictKey[code];
}
