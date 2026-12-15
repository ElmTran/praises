<script setup lang="ts">
import { onUnmounted } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useRouter } from "vue-router";
import TitleBar from "./components/TitleBar/index.vue";
import { useTtsStore } from "./store/tts";

const router = useRouter();
const tts = useTtsStore();
if (isTauri()) {
  const navigation = listen<string>("Navigate", ({ payload }) =>
    router.push(payload),
  );
  const selection = listen<string>("PlayAudio", ({ payload }) =>
    tts.convert(payload),
  );
  onUnmounted(() => {
    navigation.then((stop) => stop());
    selection.then((stop) => stop());
  });
}
</script>

<template>
  <TitleBar />
  <router-view v-slot="{ Component }">
    <KeepAlive include="SpeechStudio">
      <component :is="Component" />
    </KeepAlive>
  </router-view>
</template>
