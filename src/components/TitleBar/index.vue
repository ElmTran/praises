<script setup lang="ts">
import { onUnmounted, ref } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Mic, Minus, Settings, Square, X } from "@lucide/vue";

const win = isTauri() ? getCurrentWindow() : null;
const maximized = ref(false);
if (win) {
  const update = async () => {
    maximized.value = await win.isMaximized();
  };
  update();
  const unlisten = win.onResized(update);
  onUnmounted(() => unlisten.then((stop) => stop()));
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <div class="brand" data-tauri-drag-region>
      <img src="/praises.svg" alt="" draggable="false" />Praises
    </div>
    <nav>
      <RouterLink to="/"><Mic />{{ $t("ui.studio") }}</RouterLink>
      <RouterLink to="/setting"><Settings />{{ $t("ui.settings") }}</RouterLink>
    </nav>
    <div v-if="win" class="window-actions">
      <button :aria-label="$t('ui.minimize')" @click="win.minimize()">
        <Minus />
      </button>
      <button
        :aria-label="maximized ? $t('ui.restore') : $t('ui.maximize')"
        @click="win.toggleMaximize()"
      >
        <Copy v-if="maximized" /><Square v-else />
      </button>
      <button :title="$t('ui.hide')" @click="win.hide()"><X /></button>
    </div>
  </header>
</template>

<style scoped lang="scss">
.titlebar {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  background: rgb(255 255 255 / 16%);
  border-bottom: 1px solid var(--line);
  padding-left: var(--gutter);
  user-select: none;
}
.brand,
nav,
a,
.window-actions {
  display: flex;
  align-items: center;
}
.brand {
  gap: 10px;
  font-size: 21px;
  font-weight: 730;
  letter-spacing: -0.9px;
}
.brand img {
  width: 32px;
  pointer-events: none;
}
nav {
  height: 100%;
  gap: 26px;
  padding-right: var(--gutter);
}
a {
  height: 100%;
  gap: 8px;
  color: var(--muted);
  font-weight: 550;
  text-decoration: none;
  padding: 0 6px;
  position: relative;
  &:hover,
  &.router-link-active {
    color: var(--accent);
  }
  &.router-link-active::after {
    position: absolute;
    content: "";
    height: 2px;
    inset: auto 6px -1px;
    background: var(--accent);
    border-radius: 3px 3px 0 0;
  }
}
.window-actions {
  justify-self: end;
  margin-right: 8px;
}
.window-actions button {
  width: 40px;
  height: 32px;
}
.window-actions svg {
  width: 14px;
}
.window-actions button:last-child:hover {
  color: white;
  background: #d63846;
}
</style>
