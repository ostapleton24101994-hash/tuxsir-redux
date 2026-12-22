<script setup lang="ts">
// Battery level from the pad's input stream (PROTOCOL.md: bytes 35-36).
import { computed } from "vue";
import { battery } from "../store";

const level = computed(() => battery.level ?? 0);
const colour = computed(() => (level.value > 50 ? "#3ecf6e" : level.value >= 20 ? "#e9b949" : "#e0463f"));
// Inner fill: 2..20 px wide inside a 24 px body.
const fill = computed(() => Math.max(1.5, (level.value / 100) * 18));
const title = computed(() => `Controller battery ${level.value}%${battery.charging ? ", charging" : battery.left ? `, ${battery.left} left` : ""}`);
</script>

<template>
  <span v-if="battery.level !== null" class="battery" :title="title">
    <svg width="28" height="14" viewBox="0 0 28 14" aria-hidden="true">
      <rect x="0.75" y="0.75" width="22.5" height="12.5" rx="2.5" fill="none" stroke="currentColor" stroke-opacity="0.7" stroke-width="1.5" />
      <rect x="24.5" y="4.5" width="2.5" height="5" rx="1" fill="currentColor" fill-opacity="0.7" />
      <rect x="3" y="3" :width="fill" height="8" rx="1" :fill="colour" class="fill" />
      <path v-if="battery.charging" d="M13.2 1.6 8.4 7.6h3.4l-1.2 4.8 4.9-6.2h-3.5z" fill="#fff" stroke="#121316" stroke-width="0.8" stroke-linejoin="round" />
    </svg>
    <span class="pct" :style="{ color: colour }">{{ level }}%</span>
  </span>
</template>

<style scoped>
.battery { display: inline-flex; align-items: center; gap: 4px; margin-left: 6px; color: #aeb2ba; }
.fill { transition: width 0.4s ease, fill 0.4s ease; }
.pct { font-variant-numeric: tabular-nums; font-size: 13px; }
</style>
