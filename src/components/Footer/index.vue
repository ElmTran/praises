<script setup lang="ts">
import { ref, watch } from "vue";
import {
  Download,
  Pause,
  Play,
  RotateCcw,
  RotateCw,
  Volume2,
  VolumeX,
} from "@lucide/vue";
import { ElMessage } from "element-plus";
import { save } from "@tauri-apps/plugin-dialog";
import { writeFile } from "@tauri-apps/plugin-fs";
import { useTtsStore } from "../../store/tts";
import { useSettingStore } from "../../store/setting";
import { $t } from "../../locales";

const tts = useTtsStore();
const settings = useSettingStore();
const player = ref<HTMLAudioElement>();
const playing = ref(false);
const muted = ref(false);
const volume = ref(1);
const position = ref(0);
const duration = ref(0);
const exporting = ref(false);

watch(
  [() => tts.audio, player],
  ([audio, element], _, onCleanup) => {
    if (!audio || !element) return;
    duration.value = position.value = 0;
    const url = URL.createObjectURL(audio);
    element.src = url;
    onCleanup(() => URL.revokeObjectURL(url));
    if (settings.autoplay) play();
  },
  { flush: "post" },
);

async function play() {
  try {
    await player.value?.play();
  } catch {
    ElMessage.error($t("ui.playFailed"));
  }
}
function seek(time: number) {
  if (player.value)
    player.value.currentTime = Math.max(0, Math.min(time, duration.value));
}
function timestamp(seconds: number) {
  return `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
}
async function exportAudio() {
  const audio = tts.audio;
  if (!audio) return;
  exporting.value = true;
  try {
    const ext = audio.type === "audio/wav" ? "wav" : "mp3";
    const path = await save({
      defaultPath: `Praises-${Date.now()}.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!path) return;
    await writeFile(path, new Uint8Array(await audio.arrayBuffer()));
    ElMessage.success($t("ui.exported"));
  } catch {
    ElMessage.error($t("ui.exportFailed"));
  } finally {
    exporting.value = false;
  }
}
</script>

<template>
  <footer class="player">
    <audio
      ref="player"
      :volume="volume"
      :muted="muted"
      @play="playing = true"
      @pause="playing = false"
      @timeupdate="position = player!.currentTime"
      @loadedmetadata="duration = player!.duration"
      @error="ElMessage.error($t('ui.playFailed'))"
    />
    <div class="transport">
      <button
        class="icon"
        :disabled="!duration"
        :aria-label="$t('ui.back')"
        :title="$t('ui.back')"
        @click="seek(position - 5)"
      >
        <RotateCcw /><span>5</span>
      </button>
      <button
        class="play"
        :disabled="!duration"
        :title="$t(playing ? 'ui.pause' : 'ui.play')"
        @click="playing ? player?.pause() : play()"
      >
        <Pause v-if="playing" /><Play v-else />
      </button>
      <button
        class="icon"
        :disabled="!duration"
        :aria-label="$t('ui.forward')"
        :title="$t('ui.forward')"
        @click="seek(position + 5)"
      >
        <RotateCw /><span>5</span>
      </button>
    </div>
    <div class="timeline">
      <span>{{ timestamp(position) }}</span>
      <input
        type="range"
        :aria-label="$t('ui.seek')"
        :value="position"
        :max="duration || 1"
        step="0.01"
        :disabled="!duration"
        :style="{ '--fill': `${duration ? (position / duration) * 100 : 0}%` }"
        @input="seek(($event.target as HTMLInputElement).valueAsNumber)"
      />
      <span>{{ timestamp(duration) }}</span>
    </div>
    <div class="volume">
      <button
        class="icon"
        :title="$t(muted ? 'ui.unmute' : 'ui.mute')"
        @click="muted = !muted"
      >
        <VolumeX v-if="muted || !volume" /><Volume2 v-else />
      </button>
      <input
        type="range"
        :aria-label="$t('ui.volume')"
        :value="muted ? 0 : volume"
        max="1"
        step="0.01"
        :style="{ '--fill': `${muted ? 0 : volume * 100}%` }"
        @input="
          volume = ($event.target as HTMLInputElement).valueAsNumber;
          muted = false;
        "
      />
    </div>
    <button
      class="secondary"
      :disabled="!tts.audio || exporting"
      @click="exportAudio"
    >
      <Download />{{ $t("ui.export") }}
    </button>
  </footer>
</template>

<style scoped lang="scss">
.player,
.transport,
.timeline,
.volume {
  display: flex;
  align-items: center;
}
.player {
  grid-column: 1 / -1;
  padding: 18px var(--gutter);
  border-top: 1px solid var(--line);
  background: rgb(255 255 255 / 24%);
  gap: clamp(16px, 3vw, 48px);
}
.transport {
  gap: 8px;
}
.transport .icon {
  position: relative;
}
.transport .icon svg {
  width: 21px;
  height: 21px;
}
.transport .icon span {
  position: absolute;
  margin-top: 2px;
  font-size: 9px;
  font-weight: 650;
}
.play {
  width: 44px;
  height: 44px;
  border-radius: 50%;
  background: var(--accent);
  color: white;
}
.play:disabled {
  background: rgb(68 65 129 / 8%);
  color: #8388a3;
}
.play:hover:not(:disabled) {
  background: #5235cd;
}
.play svg {
  fill: currentColor;
}
.timeline {
  flex: 1;
  gap: 14px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  color: var(--muted);
}
.volume {
  gap: 4px;
}
.volume input {
  width: clamp(60px, 7vw, 96px);
}
.volume input::-webkit-slider-thumb,
.timeline input::-webkit-slider-thumb {
  width: 12px;
  height: 12px;
  background: var(--accent);
}
.secondary {
  font-size: 13px;
}
@media (max-height: 675px) {
  .player {
    padding-block: 10px;
  }
}
</style>
