<script setup lang="ts">
import { computed, ref } from "vue";
import {
  Bookmark,
  BookmarkPlus,
  Boxes,
  ChevronRight,
  Globe2,
  RotateCcw,
  SlidersHorizontal,
} from "@lucide/vue";
import { ElDialog, ElMessage, ElOption, ElSelect } from "element-plus";
import { useTtsStore } from "../../../store/tts";
import { useSettingStore } from "../../../store/setting";
import { qwenModelOptions, type SpeakerOption } from "../../../utils/constants";
import { $t } from "../../../locales";

const tts = useTtsStore();
const settings = useSettingStore();
const engines = computed(() => ({
  msedge: "Microsoft Edge",
  azure: "Azure",
  tiktok: "TikTok",
  qwen: $t("tts.qwen.qwen"),
}));
const azureVoice = computed(() =>
  tts.service === "azure" ? (tts.speaker as SpeakerOption) : undefined,
);
const sliders = ["rate", "pitch"] as const;
const dialog = ref(false);
const name = ref("");
const saving = ref(false);
const duplicate = computed(() =>
  settings.ttsTemplate.some((item) => item.name === name.value.trim()),
);
const preset = computed(
  () =>
    settings.ttsTemplate.find(
      ({ value }) =>
        value.language === tts.voice.language &&
        value.speaker === tts.voice.speaker &&
        value.pitch === tts.voice.pitch &&
        value.rate === tts.voice.rate &&
        (tts.service !== "azure" ||
          (value.style === tts.voice.style && value.role === tts.voice.role)),
    )?.name,
);

function applyPreset(name: string) {
  const item = settings.ttsTemplate.find((entry) => entry.name === name);
  if (!item) return;
  // Older presets also contain editor state and the engine. Only restore voice controls.
  const { language, speaker, pitch, rate, style, role } = item.value;
  Object.assign(tts.voice, { language, speaker, pitch, rate, style, role });
}

async function savePreset() {
  if (!name.value.trim() || duplicate.value || saving.value) return;
  saving.value = true;
  if (
    await settings.addTemplate({
      name: name.value.trim(),
      value: { ...tts.voice },
    })
  ) {
    dialog.value = false;
    ElMessage.success($t("ui.saved"));
  }
  saving.value = false;
}
</script>

<template>
  <aside class="voices">
    <div class="heading">
      <h2><SlidersHorizontal />{{ $t("ui.voice") }}</h2>
      <button
        v-if="tts.microsoft && !tts.ssml"
        class="icon"
        :title="$t('ui.reset')"
        @click="
          Object.assign(tts.voice, { rate: 0, pitch: 0, style: '', role: '' })
        "
      >
        <RotateCcw />
      </button>
    </div>
    <div class="field">
      <label for="engine">{{ $t("ui.engine") }}</label>
      <ElSelect
        id="engine"
        :model-value="tts.service"
        @change="tts.selectService"
      >
        <template #prefix><Boxes /></template>
        <ElOption
          v-for="(label, value) in engines"
          :key="value"
          :value="value"
          :label="label"
        />
      </ElSelect>
      <RouterLink v-if="tts.missingKey" class="configure" to="/setting">
        {{ $t("ui.credentials", { name: engines[tts.service] })
        }}<ChevronRight />
      </RouterLink>
    </div>
    <template v-if="tts.ssml">
      <p class="notice">{{ $t("ui.ssmlHint") }}</p>
      <p v-if="tts.service === 'msedge'" class="notice">
        {{ $t("ui.edgeSsml") }}
      </p>
    </template>
    <template v-else>
      <div v-if="tts.service === 'qwen'" class="field">
        <label for="model">{{ $t("tts.qwen.model") }}</label>
        <ElSelect id="model" v-model="tts.model">
          <ElOption
            v-for="item in qwenModelOptions"
            :key="item.value"
            v-bind="item"
          />
        </ElSelect>
      </div>
      <div v-else class="field">
        <label for="language">{{ $t("tts.azure.language") }}</label>
        <ElSelect
          id="language"
          :model-value="tts.voice.language"
          filterable
          :no-match-text="$t('ui.noMatch')"
          @change="tts.selectLanguage"
        >
          <template #prefix><Globe2 /></template>
          <ElOption
            v-for="item in tts.languages"
            :key="item.value"
            :value="item.value"
            :label="item.label"
          />
        </ElSelect>
      </div>
      <div class="field">
        <label for="speaker">{{ $t("tts.azure.speaker") }}</label>
        <ElSelect
          id="speaker"
          :model-value="tts.voice.speaker"
          filterable
          :no-match-text="$t('ui.noMatch')"
          @change="tts.selectSpeaker"
        >
          <template #prefix><span class="orb" /></template>
          <ElOption
            v-for="item in tts.speakers"
            :key="item.value"
            :value="item.value"
            :label="item.label"
          />
        </ElSelect>
      </div>
      <div
        v-if="azureVoice?.styles.length || azureVoice?.roles?.length"
        class="expression"
      >
        <div v-if="azureVoice.styles.length" class="field">
          <label for="style">{{ $t("tts.azure.style") }}</label>
          <ElSelect
            id="style"
            v-model="tts.voice.style"
            :empty-values="[undefined, null]"
          >
            <ElOption value="" :label="$t('ui.natural')" />
            <ElOption
              v-for="item in azureVoice.styles"
              :key="item.value"
              v-bind="item"
            />
          </ElSelect>
        </div>
        <div v-if="azureVoice.roles?.length" class="field">
          <label for="role">{{ $t("tts.azure.role") }}</label>
          <ElSelect
            id="role"
            v-model="tts.voice.role"
            :empty-values="[undefined, null]"
          >
            <ElOption value="" :label="$t('ui.default')" />
            <ElOption
              v-for="item in azureVoice.roles"
              :key="item.value"
              v-bind="item"
            />
          </ElSelect>
        </div>
      </div>
      <template v-if="tts.microsoft">
        <div class="controls">
          <div v-for="key in sliders" :key="key" class="control">
            <div class="field-title">
              <label :for="key">{{ $t(`tts.azure.${key}`) }}</label>
              <button
                class="value"
                :title="$t('ui.reset')"
                @click="tts.voice[key] = 0"
              >
                {{ tts.voice[key] > 0 ? "+" : "" }}{{ tts.voice[key]
                }}{{
                  key === "pitch" && tts.service === "msedge" ? " Hz" : "%"
                }}
              </button>
            </div>
            <input
              :id="key"
              v-model.number="tts.voice[key]"
              type="range"
              min="-100"
              max="100"
              :style="{ '--fill': `${(tts.voice[key] + 100) / 2}%` }"
            />
          </div>
        </div>
        <div class="field presets">
          <label for="preset">{{ $t("ui.presets") }}</label>
          <div class="preset-actions">
            <ElSelect
              id="preset"
              :model-value="preset"
              :disabled="!settings.ttsTemplate.length"
              :placeholder="
                $t(
                  settings.ttsTemplate.length
                    ? 'ui.choosePreset'
                    : 'ui.noPreset',
                )
              "
              @change="applyPreset"
            >
              <template #prefix><Bookmark /></template>
              <ElOption
                v-for="item in settings.ttsTemplate"
                :key="item.name"
                :value="item.name"
              />
            </ElSelect>
            <button
              class="secondary"
              :title="$t('ui.savePreset')"
              @click="
                name = '';
                dialog = true;
              "
            >
              <BookmarkPlus />{{ $t("tts.azure.save") }}
            </button>
          </div>
        </div>
      </template>
    </template>
    <ElDialog
      v-model="dialog"
      :title="$t('ui.savePreset')"
      width="380px"
      align-center
      append-to-body
      destroy-on-close
    >
      <form id="save-preset" class="field" @submit.prevent="savePreset">
        <label for="name">{{ $t("ui.presetName") }}</label>
        <input
          id="name"
          v-model="name"
          class="text-input"
          maxlength="48"
          required
        />
        <p v-if="dialog && duplicate && !saving" role="alert">
          {{ $t("ui.duplicate") }}
        </p>
      </form>
      <template #footer>
        <button @click="dialog = false">{{ $t("ui.cancel") }}</button>
        <button
          class="primary"
          type="submit"
          form="save-preset"
          :disabled="!name.trim() || duplicate || saving"
        >
          {{ $t("tts.azure.save") }}
        </button>
      </template>
    </ElDialog>
  </aside>
</template>

<style scoped lang="scss">
.voices {
  --spacing: clamp(16px, 2.8vh, 30px);
  display: flex;
  flex-direction: column;
  gap: var(--spacing);
  overflow-y: auto;
  min-height: 0;
  margin-block: var(--inset);
  padding: 4px var(--gutter) 0;
  border-left: 1px solid var(--line);
}
.voices :deep(.el-select__wrapper) {
  padding-inline: 0;
  font-weight: 540;
  background: transparent;
  border-radius: 0;
}
.voices :deep(.el-select__wrapper.is-hovering:not(.is-focused)) {
  background: transparent;
  box-shadow: inset 0 -1px var(--line);
}
.voices :deep(.el-select__wrapper.is-hovering .el-select__caret) {
  color: var(--accent);
}
.heading,
.field-title,
.preset-actions,
.expression,
.configure {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.heading {
  min-height: 26px;
}
.heading button {
  margin: -4px -7px -4px 0;
}
.heading svg,
.preset-actions svg {
  width: 16px;
}
.orb {
  display: block;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background:
    radial-gradient(at 28% 24%, #ffdff7, transparent 47%),
    radial-gradient(at 75% 85%, #6056f8, transparent 55%),
    linear-gradient(135deg, #80cbfc, #bd86fb 60%, #ffb4ca);
}
.configure {
  justify-content: flex-start;
  gap: 3px;
  font-size: 13px;
  color: var(--accent);
  text-decoration: none;
}
.configure:hover {
  text-decoration: underline;
}
.notice {
  color: var(--muted);
  line-height: 1.65;
  font-size: 13px;
}
.expression > * {
  flex: 1;
}
.controls,
.presets {
  border-top: 1px solid var(--line);
  padding-top: var(--spacing);
}
.controls {
  display: grid;
  gap: 10px;
}
.control {
  display: grid;
  gap: 4px;
}
.value {
  min-height: 24px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  color: var(--accent);
  padding: 0 6px;
  margin-right: -6px;
}
.presets {
  margin-top: auto;
}
.preset-actions button {
  flex: none;
  gap: 5px;
  color: var(--accent);
  font-size: 13px;
}
[role="alert"] {
  color: var(--danger);
  font-size: 13px;
}
@media (max-height: 740px) {
  .voices {
    --spacing: 14px;
  }
  .controls {
    gap: 5px;
  }
  .field {
    gap: 5px;
  }
}
@media (max-height: 635px) {
  .voices {
    --spacing: 12px;
  }
  .voices > .field:not(.presets) {
    display: grid;
    align-items: center;
    grid-template-columns: 65px minmax(0, 1fr);
  }
  .configure {
    grid-column: 1 / -1;
  }
  .controls {
    gap: 8px;
  }
  .control {
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 12px;
  }
  .field-title {
    min-width: 102px;
  }
  .value {
    white-space: nowrap;
  }
}
</style>
