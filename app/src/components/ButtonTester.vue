<script setup lang="ts">
// Live button tester: what you're pressing vs what the controller sends
// (they differ when a button is remapped). Read-only.
import { computed } from "vue";
import { live, status } from "../store";
import LiveHint from "./LiveHint.vue";
import { BUTTON_LABELS } from "../types";
const name = (n: string) => BUTTON_LABELS[n] ?? ({ lt: "LT", rt: "RT", l4: "L4", r4: "R4", m: "M" } as Record<string, string>)[n] ?? n.toUpperCase();
const pressed = computed(() => live.value?.pressed ?? []);
const sent = computed(() => live.value?.sent ?? []);
</script>
<template>
  <LiveHint />
  <div class="bt">
    <template v-if="status.connected && live">
      <div><small>Pressing</small><span v-if="!pressed.length" class="none">nothing</span><kbd v-for="n in pressed" :key="n" class="p">{{ name(n) }}</kbd></div>
      <div><small>Sent to games</small><span v-if="!sent.length" class="none">nothing</span><kbd v-for="n in sent" :key="n" class="s">{{ name(n) }}</kbd></div>
    </template>
    <span v-else class="none">Button tester: connect the controller to see presses live.</span>
  </div>
</template>
<style scoped>
.bt { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; background: #101114; border: 1px solid #2a2d33; border-radius: 8px; min-height: 52px; justify-content: center; }
.bt div { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
small { width: 92px; color: #8b8f98; font-size: 12px; }
kbd { border-radius: 6px; padding: 2px 8px; font: 600 12px system-ui; color: #fff; border: 1px solid; }
kbd.p { background: #3ecf6e33; border-color: #3ecf6e; }
kbd.s { background: #e0463f33; border-color: var(--accent, #e0463f); }
.none { color: #6b6f78; font-size: 12px; }
</style>
