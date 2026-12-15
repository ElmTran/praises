<script setup lang="ts">
import { isTauri } from "@tauri-apps/api/core";
import { ElOption, ElSelect } from "element-plus";
import { Keyboard, Settings2, X } from "@lucide/vue";
import { useSettingStore } from "../../../store/setting";

const settings = useSettingStore();
async function toggleAutoplay() {
  const value = !settings.autoplay;
  if (await settings.save("tts.autoplay", value)) settings.autoplay = value;
}
function record(e: KeyboardEvent) {
  if (e.key === "Tab") return;
  e.preventDefault();
  if (e.repeat) return;
  if (e.key === "Escape") (e.target as HTMLInputElement).blur();
  if (e.key === "Backspace" || e.key === "Delete") settings.setListeningKey("");
  if (!/^Key[A-Z]$/.test(e.code) || !(e.altKey || e.ctrlKey || e.shiftKey))
    return;
  const keys = [
    e.ctrlKey && "Ctrl",
    e.altKey && "Alt",
    e.shiftKey && "Shift",
    e.code.slice(-1),
  ];
  settings.setListeningKey(keys.filter(Boolean).join("+"));
}
</script>

<template>
  <section class="panel">
    <h2><Settings2 />{{ $t("ui.general") }}</h2>
    <div class="row">
      <label for="locale">{{ $t("ui.interface") }}</label>
      <ElSelect
        id="locale"
        :model-value="settings.locale"
        @change="settings.setLocale"
      >
        <ElOption label="English" value="en-US" />
        <ElOption label="简体中文" value="zh-CN" />
      </ElSelect>
    </div>
    <div class="row">
      <label for="autoplay">{{ $t("ui.autoplay") }}</label>
      <button
        id="autoplay"
        role="switch"
        :aria-label="$t('ui.autoplay')"
        :aria-checked="settings.autoplay"
        @click="toggleAutoplay"
      />
    </div>
    <div class="row">
      <div>
        <label for="shortcut">{{ $t("ui.shortcut") }}</label>
        <p>{{ $t("ui.keyHint") }}</p>
      </div>
      <div class="shortcut">
        <Keyboard />
        <input
          id="shortcut"
          class="text-input"
          readonly
          :disabled="!isTauri()"
          :value="settings.listeningKey"
          :placeholder="$t('ui.record')"
          @keydown="record"
        />
        <button
          v-if="settings.listeningKey"
          class="icon"
          :title="$t('ui.removeKey')"
          @click="settings.setListeningKey('')"
        >
          <X />
        </button>
      </div>
    </div>
  </section>
</template>

<style scoped lang="scss">
.row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 24px;
  min-height: 62px;
  padding: 12px 0;
}
h2 {
  margin-bottom: 10px;
}
.row:last-child {
  padding-bottom: 0;
}
[role="switch"] {
  border-radius: 20px;
  width: 42px;
  min-height: 24px;
  padding: 3px;
  background: #c7cada;
  justify-content: start;
  &::before {
    content: "";
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: white;
    box-shadow: 0 1px 3px #20213330;
    transition: transform 0.15s;
  }
  &[aria-checked="true"] {
    background: var(--accent);
  }
  &[aria-checked="true"]::before {
    transform: translateX(18px);
  }
}
.shortcut,
.el-select {
  width: 205px;
  flex: none;
}
.shortcut {
  position: relative;
  display: flex;
  align-items: center;
}
.shortcut input {
  padding-inline: 38px 34px;
}
.shortcut > svg {
  position: absolute;
  left: 11px;
  color: var(--muted);
  pointer-events: none;
}
.shortcut button {
  position: absolute;
  right: 4px;
}
</style>
