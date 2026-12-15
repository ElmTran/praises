import { reactive, ref } from "vue";
import { defineStore } from "pinia";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { ElMessage } from "element-plus";
import { $t, setupI18n, type SupportedLanguagesType } from "../locales";
import { initStore, persist } from "./config";

export type VoiceSettings = {
  language: string;
  speaker: string;
  style: string;
  role: string;
  rate: number;
  pitch: number;
};

type Template = { name: string; value: VoiceSettings };

export const useSettingStore = defineStore("setting", () => {
  const azure = reactive({ region: "", subscription: "" });
  const qwen = reactive({ apiKey: "" });
  const autoplay = ref(false);
  const ttsTemplate = ref<Template[]>([]);
  const locale = ref<SupportedLanguagesType>(
    navigator.language.startsWith("zh") ? "zh-CN" : "en-US",
  );
  const listeningKey = ref("");

  async function load() {
    let loadFailed = false;
    try {
      const store = await initStore();
      if (store) {
        const endpoint = await store.get<string>("azure.endpoint");
        azure.region = endpoint?.match(/^https:\/\/([\w-]+)\./)?.[1] ?? "";
        azure.subscription =
          (await store.get<string>("azure.subscription")) ?? "";
        qwen.apiKey = (await store.get<string>("qwen.api_key")) ?? "";
        autoplay.value = (await store.get<boolean>("tts.autoplay")) ?? false;
        ttsTemplate.value = (await store.get<Template[]>("tts.template")) ?? [];
        locale.value =
          (await store.get<SupportedLanguagesType>("locale")) ?? locale.value;
        listeningKey.value =
          (await store.get<string>("hotkey_listen_to_selection")) ?? "";
      }
    } catch {
      loadFailed = true;
    }
    await setupI18n({ defaultLocale: locale.value });
    if (loadFailed) ElMessage.error($t("ui.loadFailed"));
  }

  async function save(key: string, value: unknown) {
    if (!isTauri()) return true;
    try {
      await persist(key, value);
      return true;
    } catch {
      ElMessage.error($t("ui.saveFailed"));
      return false;
    }
  }

  async function setLocale(value: SupportedLanguagesType) {
    if (await save("locale", value)) {
      locale.value = value;
      await setupI18n({ defaultLocale: value });
    }
  }

  async function setListeningKey(shortcut: string) {
    if (shortcut === listeningKey.value) return;
    try {
      await invoke("register_hotkey", { shortcut });
      if (await save("hotkey_listen_to_selection", shortcut)) {
        listeningKey.value = shortcut;
      } else {
        await invoke("register_hotkey", { shortcut: listeningKey.value });
      }
    } catch {
      ElMessage.error($t("ui.keyFailed"));
    }
  }

  async function addTemplate(template: Template) {
    const updated = [...ttsTemplate.value, template];
    if (!(await save("tts.template", updated))) return false;
    ttsTemplate.value = updated;
    return true;
  }

  return {
    azure,
    qwen,
    autoplay,
    ttsTemplate,
    locale,
    listeningKey,
    load,
    save,
    setLocale,
    setListeningKey,
    addTemplate,
  };
});
