<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import {
  AudioLines,
  ClipboardPaste,
  CodeXml,
  Copy,
  FileText,
  LoaderCircle,
  Text,
  Trash2,
  Undo2,
  X,
} from "@lucide/vue";
import { ElMessage } from "element-plus";
import { $t } from "../../locales";
import { useTtsStore } from "../../store/tts";
import VoicePanel from "./components/VoicePanel.vue";
import Player from "../../components/Footer/index.vue";

defineOptions({ name: "SpeechStudio" });
const tts = useTtsStore();
const editor = ref<HTMLTextAreaElement>();
const cleared = ref("");
const count = computed(() => Array.from(tts.input).length.toLocaleString());
const hint = computed(() => $t(tts.ssml ? "ui.markup" : "ui.input"));
watch(
  () => tts.ssml,
  () => {
    cleared.value = "";
  },
);
watch(
  () => [tts.input, tts.service],
  () => {
    tts.failure = "";
  },
);

function insert(text: string) {
  tts.input = text;
  cleared.value = "";
  nextTick(() => editor.value?.focus());
}

function sample() {
  const { language, speaker } = tts.voice;
  const text = $t("ui.example");
  insert(
    tts.ssml
      ? `<speak version="1.0" xmlns="http://www.w3.org/2001/10/synthesis" xml:lang="${language}">\n  <voice name="${speaker}">\n    ${text}\n  </voice>\n</speak>`
      : text,
  );
}

async function paste() {
  try {
    const text = await navigator.clipboard.readText();
    if (text && !tts.input) insert(text);
    else editor.value?.focus();
  } catch {
    editor.value?.focus();
    ElMessage.info($t("ui.pasteHint"));
  }
}

async function copy() {
  try {
    await navigator.clipboard.writeText(tts.input);
    ElMessage.success($t("ui.copied"));
  } catch {
    editor.value?.select();
    document.execCommand("copy");
  }
}
</script>

<template>
  <main
    class="studio"
    @keydown.ctrl.enter.prevent="!$event.isComposing && tts.convert()"
  >
    <section class="editor">
      <div class="toolbar">
        <div v-if="tts.microsoft" class="modes">
          <button :aria-pressed="!tts.ssml" @click="tts.ssml = false">
            <Text />{{ $t("ui.plain") }}
          </button>
          <button :aria-pressed="tts.ssml" @click="tts.ssml = true">
            <CodeXml />SSML
          </button>
        </div>
        <h2 v-else><Text />{{ $t("ui.plain") }}</h2>
        <div class="tools">
          <button
            class="icon"
            :title="$t('ui.copy')"
            :disabled="!tts.input"
            @click="copy"
          >
            <Copy />
          </button>
          <button
            v-if="cleared && !tts.input"
            class="icon"
            :title="$t('ui.undo')"
            @click="insert(cleared)"
          >
            <Undo2 />
          </button>
          <button
            v-else
            class="icon clear"
            :title="$t('ui.clear')"
            :disabled="!tts.input"
            @click="
              cleared = tts.input;
              tts.input = '';
            "
          >
            <Trash2 />
          </button>
        </div>
      </div>
      <div class="writing-area">
        <textarea
          ref="editor"
          v-model="tts.input"
          :aria-label="hint"
          :placeholder="hint"
          :class="{ code: tts.ssml }"
          :spellcheck="!tts.ssml"
          @input="cleared = ''"
        />
        <div v-if="!tts.input" class="empty">
          <svg viewBox="0 0 360 108" aria-hidden="true" class="wave">
            <defs>
              <linearGradient id="voice-ribbon">
                <stop stop-color="#58c8ff" stop-opacity="0" />
                <stop offset=".24" stop-color="#589aff" />
                <stop offset=".52" stop-color="#6543fb" />
                <stop offset=".76" stop-color="#af65fa" />
                <stop offset="1" stop-color="#ff97d0" stop-opacity="0" />
              </linearGradient>
            </defs>
            <g
              stroke="url(#voice-ribbon)"
              fill="none"
              stroke-width="1.2"
              stroke-opacity=".54"
            >
              <path
                v-for="i in 32"
                :key="i"
                :d="`M0 55 C65 ${55 + i * 0.32} 70 ${6 + i * 2} 117 ${55 + i * 0.84} S171 ${-35 + i * 2.4} 208 ${32 + i * 1.65} S257 ${96 - i * 2.6} 285 ${64 - i * 0.63} S328 55 360 55`"
              />
            </g>
          </svg>
          <p>{{ hint }}</p>
          <div class="quick-actions">
            <button class="secondary" @click="paste">
              <ClipboardPaste />{{ $t("ui.paste") }}
            </button>
            <button class="secondary" @click="sample">
              <FileText />{{ $t("ui.sample") }}
            </button>
          </div>
        </div>
      </div>
      <div v-if="tts.failure" class="error" role="alert">
        <span>{{ $t("ui.failed") }} · {{ tts.failure }}</span>
        <button
          class="icon"
          :title="$t('ui.dismiss')"
          @click="tts.failure = ''"
        >
          <X />
        </button>
      </div>
      <div class="editor-actions">
        <span>{{ $t("ui.count", { count }) }}</span>
        <button
          class="primary"
          :disabled="tts.busy || !tts.input.trim() || tts.missingKey"
          aria-keyshortcuts="Control+Enter"
          @click="tts.convert()"
        >
          <LoaderCircle v-if="tts.busy" class="spin" /><AudioLines v-else />
          {{ $t(tts.busy ? "ui.generating" : "ui.generate") }}
          <kbd>Ctrl ↵</kbd>
        </button>
      </div>
    </section>
    <VoicePanel />
    <Player />
  </main>
</template>

<style scoped lang="scss">
.studio {
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(280px, 30vw, 380px);
  grid-template-rows: minmax(0, 1fr) auto;
  --inset: clamp(16px, 3.5vh, 36px);
  width: 100%;
  max-width: 1600px;
  margin: auto;
  height: 100%;
  min-height: 0;
}
.editor {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: var(--inset) var(--gutter);
}
.toolbar,
.editor-actions,
.tools,
.modes,
.quick-actions,
.error {
  display: flex;
  align-items: center;
}
.toolbar,
.editor-actions {
  justify-content: space-between;
  gap: 8px;
}
.modes {
  gap: 6px;
}
.modes button {
  font-size: 13px;
  color: var(--muted);
}
.modes button[aria-pressed="true"] {
  color: var(--accent);
  background: var(--soft);
}
.modes svg,
.quick-actions svg {
  width: 16px;
}
.tools {
  gap: 4px;
}
.clear:hover:not(:disabled) {
  color: var(--danger);
  background: #fff1f4;
}
.writing-area {
  position: relative;
  flex: 1;
  min-height: 0;
}
textarea {
  width: 100%;
  height: 100%;
  border: 0;
  resize: none;
  outline: none;
  background: transparent;
  padding: 24px 2px;
  font-size: 17px;
  line-height: 1.85;
  caret-color: var(--accent);
  &.code {
    font:
      14px/1.8 Consolas,
      monospace;
  }
  &:not(:focus)::placeholder {
    color: transparent;
  }
}
.empty {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  pointer-events: none;
  user-select: none;
  padding-bottom: 5%;
}
.wave {
  width: min(78%, 400px);
  max-height: 36%;
  margin-bottom: 16px;
}
.empty p {
  color: #444860;
  font-size: 18px;
  font-weight: 540;
  letter-spacing: -0.3px;
}
.quick-actions {
  gap: 12px;
  margin-top: 12px;
}
.quick-actions button {
  pointer-events: auto;
  font-size: 13px;
  color: var(--accent);
}
.quick-actions button:hover {
  background: var(--soft);
}
textarea:focus + .empty {
  display: none;
}
.editor-actions {
  color: var(--muted);
  font-size: 13px;
}
.editor-actions button {
  font-size: 14px;
}
kbd {
  font-size: 12px;
  font-family: inherit;
  opacity: 0.85;
  padding-left: 10px;
  margin-left: 4px;
  border-left: 1px solid currentColor;
}
.error {
  color: var(--danger);
  background: #fff2f5;
  padding: 6px 10px;
  font-size: 13px;
  margin-bottom: 12px;
  border-radius: 8px;
  justify-content: space-between;
}
.error span {
  overflow-wrap: anywhere;
  max-height: 65px;
  overflow: auto;
}
.spin {
  animation: spin 1s linear infinite;
}
@keyframes spin {
  to {
    transform: rotate(1turn);
  }
}
@media (max-width: 900px) {
  kbd {
    display: none;
  }
}
</style>
