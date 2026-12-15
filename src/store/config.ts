import { isTauri } from "@tauri-apps/api/core";
import { appConfigDir, join } from "@tauri-apps/api/path";
import { getStore, type Store } from "@tauri-apps/plugin-store";

let store: Store | null = null;

export async function initStore() {
  if (isTauri()) {
    store = await getStore(await join(await appConfigDir(), ".config.dat"));
    if (!store) throw new Error("Configuration store not initialized");
  }
  return store;
}

export async function persist(key: string, value: unknown) {
  if (!store) throw new Error("Configuration unavailable");
  await store.set(key, value);
  await store.save();
}
