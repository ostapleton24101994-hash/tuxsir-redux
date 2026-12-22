<script setup lang="ts">
// padctl hides the pad's own remaps from games; say so while it's running.
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
const running = ref(false);
let timer: ReturnType<typeof setInterval> | undefined;
const check = async () => { running.value = await invoke<boolean>("padctl_running").catch(() => false); };
onMounted(() => { check(); timer = setInterval(check, 5000); });
onUnmounted(() => clearInterval(timer));
</script>
<template>
  <p v-if="running" class="hint"><b>padctl is running.</b> It passes games the button you physically press, so they may not see the button changes you make here. To use them, turn padctl off. Stick and trigger settings aren't affected.</p>
</template>
<style scoped>
.hint { margin: 0; padding: 8px 10px; border-radius: 8px; background: #3a2f1a; color: #e9b949; font-size: 12.5px; }
</style>
