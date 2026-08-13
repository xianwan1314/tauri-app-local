import { invoke } from "@tauri-apps/api/core";

export function getPatcherCatalog() {
  return invoke("get_patcher_catalog");
}

export function getSupportedKmis(patcherId) {
  return invoke("get_supported_kmis", { patcherId });
}

export function runBootPatch(request) {
  return invoke("run_boot_patch", { request });
}

export function revealInExplorer(path) {
  return invoke("reveal_in_explorer", { path });
}
