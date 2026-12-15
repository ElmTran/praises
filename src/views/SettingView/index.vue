<script setup lang="ts">
import { reactive } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { Eye, EyeOff, KeyRound } from "@lucide/vue";
import { ElMessage } from "element-plus";
import { $t } from "../../locales";
import { useSettingStore } from "../../store/setting";
import CommonSetting from "./components/Common.vue";

const settings = useSettingStore();
const credentials = reactive([
  {
    key: "azure.subscription",
    label: "subscriptionKey",
    value: settings.azure.subscription,
    visible: false,
  },
  {
    key: "qwen.api_key",
    label: "qwenApiKey",
    value: settings.qwen.apiKey,
    visible: false,
  },
]);
async function saveKey(item: (typeof credentials)[number]) {
  if (await settings.save(item.key, item.value)) {
    if (item.key === "azure.subscription")
      settings.azure.subscription = item.value;
    else settings.qwen.apiKey = item.value;
  } else {
    item.value =
      item.key === "azure.subscription"
        ? settings.azure.subscription
        : settings.qwen.apiKey;
  }
}
async function saveRegion(event: Event) {
  const target = event.target as HTMLInputElement;
  const region = target.value.trim().toLowerCase();
  if (region && !/^[a-z0-9-]+$/.test(region)) {
    ElMessage.error($t("ui.invalidRegion"));
    target.value = settings.azure.region;
    return;
  }
  const endpoint = region
    ? `https://${region}.tts.speech.microsoft.com/cognitiveservices/v1`
    : "";
  if (await settings.save("azure.endpoint", endpoint))
    settings.azure.region = region;
  target.value = settings.azure.region;
}
</script>

<template>
  <main class="settings">
    <div class="content">
      <div class="heading">
        <h1>{{ $t("ui.settings") }}</h1>
        <p>{{ $t(isTauri() ? "ui.autoSave" : "ui.preview") }}</p>
      </div>
      <CommonSetting />
      <section class="panel">
        <h2><KeyRound />{{ $t("ui.keys") }}</h2>
        <p>{{ $t("ui.keysHint") }}</p>
        <div class="keys">
          <div class="field">
            <label for="region">Azure {{ $t("setting.form.region") }}</label>
            <input
              id="region"
              class="text-input"
              :value="settings.azure.region"
              :placeholder="$t('ui.regionHint')"
              spellcheck="false"
              @change="saveRegion"
            />
          </div>
          <div v-for="item in credentials" :key="item.key" class="field">
            <label :for="item.key"
              >{{ item.label === "subscriptionKey" ? "Azure " : ""
              }}{{ $t(`setting.form.${item.label}`) }}</label
            >
            <div class="secret">
              <input
                :id="item.key"
                v-model.trim="item.value"
                class="text-input"
                :type="item.visible ? 'text' : 'password'"
                spellcheck="false"
                autocomplete="off"
                @change="saveKey(item)"
              />
              <button
                class="icon"
                :title="$t(item.visible ? 'ui.mask' : 'ui.reveal')"
                @click="item.visible = !item.visible"
              >
                <EyeOff v-if="item.visible" /><Eye v-else />
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
  </main>
</template>

<style scoped lang="scss">
.settings {
  overflow: auto;
}
.content {
  max-width: 860px;
  margin: auto;
  padding: var(--gutter);
  display: grid;
  gap: clamp(26px, 4vh, 44px);
}
.heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
h1 {
  font-size: 24px;
  letter-spacing: -0.6px;
}
.panel + .panel {
  padding-top: clamp(22px, 3.6vh, 36px);
  border-top: 1px solid var(--line);
}
.settings :deep(p) {
  color: var(--muted);
  font-size: 13px;
  line-height: 1.6;
  margin-top: 5px;
}
.keys {
  display: grid;
  grid-template-columns: 1fr 2fr;
  gap: 18px;
  margin-top: 20px;
}
.keys .field:last-child {
  grid-column: 1 / -1;
}
.secret {
  position: relative;
  display: flex;
  align-items: center;
}
.secret input {
  padding-right: 40px;
}
.secret button {
  position: absolute;
  right: 4px;
}
</style>
