import { computed, reactive, ref, shallowRef } from "vue";
import { defineStore } from "pinia";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { ElMessage } from "element-plus";
import { $t } from "../locales";
import { useSettingStore, type VoiceSettings } from "./setting";
import {
  languageOptions,
  qwenVoiceOptions,
  tiktokLanguageOptions,
} from "../utils/constants";

type Service = "msedge" | "azure" | "tiktok" | "qwen";

export const useTtsStore = defineStore("tts", () => {
  const settings = useSettingStore();
  const service = ref<Service>("msedge");
  const text = ref("");
  const markup = ref("");
  const ssml = ref(false);
  const microsoft = computed(
    () => service.value === "msedge" || service.value === "azure",
  );
  const model = ref("qwen-tts-latest");
  const defaults = { style: "", role: "", rate: 0, pitch: 0 };
  const initial =
    settings.locale === "zh-CN"
      ? { language: "zh-CN", speaker: "zh-CN-XiaoxiaoNeural" }
      : { language: "en-US", speaker: "en-US-AriaNeural" };
  const voices = reactive<Record<Service, VoiceSettings>>({
    msedge: { ...defaults, ...initial },
    azure: { ...defaults, ...initial },
    tiktok: { ...defaults, language: "en_us", speaker: "en_us_001" },
    qwen: { ...defaults, language: "", speaker: "Chelsie" },
  });
  const voice = computed(() => voices[service.value]);
  const languages = computed(() =>
    service.value === "tiktok"
      ? tiktokLanguageOptions.value
      : languageOptions.value,
  );
  const speakers = computed(() =>
    service.value === "qwen"
      ? qwenVoiceOptions.value
      : (languages.value.find((item) => item.value === voice.value.language)
          ?.speakers ?? []),
  );
  const speaker = computed(() =>
    speakers.value.find((item) => item.value === voice.value.speaker),
  );
  const missingKey = computed(
    () =>
      (service.value === "azure" &&
        (!settings.azure.region || !settings.azure.subscription)) ||
      (service.value === "qwen" && !settings.qwen.apiKey),
  );
  const input = computed({
    get: () => (ssml.value ? markup.value : text.value),
    set: (value: string) => {
      if (ssml.value) markup.value = value;
      else text.value = value;
    },
  });

  function selectService(value: Service) {
    service.value = value;
    if (!microsoft.value) ssml.value = false;
  }

  function selectSpeaker(value: string) {
    Object.assign(voice.value, { speaker: value, style: "", role: "" });
  }

  function selectLanguage(value: string) {
    voice.value.language = value;
    selectSpeaker(speakers.value[0].value);
  }

  const audio = shallowRef<Blob>();
  const busy = ref(false);
  const failure = ref("");

  async function convert(selection?: string) {
    const content = selection ?? input.value;
    if (busy.value || !content.trim() || missingKey.value) return;
    if (!isTauri()) {
      ElMessage.info($t("ui.desktopOnly"));
      return;
    }
    failure.value = "";
    busy.value = true;
    try {
      const data = await invoke<ArrayBuffer>("convert", {
        ...voice.value,
        service: service.value,
        text: content,
        rawSsml: selection === undefined && ssml.value,
        model: model.value,
      });
      const bytes = new Uint8Array(data);
      const wav = String.fromCharCode(...bytes.subarray(0, 4)) === "RIFF";
      audio.value = new Blob([bytes], {
        type: wav ? "audio/wav" : "audio/mpeg",
      });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      failure.value =
        message.includes("Edge") && message.includes("403")
          ? $t("ui.edgeDenied")
          : message;
    } finally {
      busy.value = false;
    }
  }

  return {
    service,
    ssml,
    input,
    microsoft,
    model,
    voice,
    languages,
    speakers,
    speaker,
    missingKey,
    selectService,
    selectLanguage,
    selectSpeaker,
    audio,
    busy,
    failure,
    convert,
  };
});
