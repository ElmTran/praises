import { invoke } from "@tauri-apps/api/core";

export interface DeviceOption {
  label: string;
  value: string;
}

export async function getDevices(): Promise<DeviceOption[]> {
  return await invoke("get_windows_devices");
}
