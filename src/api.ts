import { invoke } from "@tauri-apps/api/core";
import type { CustomRequest, OperationReport, Overview, ProfileType, SessionStatus } from "./types";
import { mockApi } from "./mock";

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const real = {
  overview: () => invoke<Overview>("get_overview"),
  rescan: () => invoke<Overview>("rescan"),
  applyProfile: (profile: ProfileType, fpsMax: number | null) =>
    invoke<OperationReport>("apply_profile", { profile, fpsMax }),
  applyCustom: (request: CustomRequest) => invoke<OperationReport>("apply_custom", { request }),
  restoreAll: () => invoke<OperationReport>("restore_all"),
  session: () => invoke<SessionStatus>("session_status"),
  openDataDir: () => invoke<void>("open_data_dir"),
};

/** Falls back to a mock when opened in a normal browser (`npm run dev`) for UI work. */
export const api = inTauri ? real : mockApi;
export const isMock = !inTauri;
