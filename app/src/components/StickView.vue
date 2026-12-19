<script setup lang="ts">
// Live stick: grey dot = where the stick physically is, red dot = what the
// controller sends after deadzones and curve. Rings show the deadzone range.
import { computed } from "vue";
const props = defineProps<{ raw?: [number, number]; out?: [number, number]; dz: { initial: number; max: number } }>();
const P = (v?: [number, number]) => (v ? { x: ((v[0] - 128) / 128) * 45, y: ((v[1] - 128) / 128) * 45 } : null);
const raw = computed(() => P(props.raw));
const out = computed(() => P(props.out));
</script>
<template>
  <div class="sv">
    <svg viewBox="-50 -50 100 100">
      <circle r="45" class="edge" />
      <circle :r="45 * dz.max / 100" class="max" />
      <circle :r="45 * dz.initial / 100" class="dz" />
      <path d="M-45 0H45M0 -45V45" class="axis" />
      <template v-if="raw && out">
        <line :x1="raw.x" :y1="raw.y" :x2="out.x" :y2="out.y" class="link" />
        <circle :cx="raw.x" :cy="raw.y" r="3.2" class="raw" />
        <circle :cx="out.x" :cy="out.y" r="3.6" class="out" />
      </template>
      <text v-else y="3" text-anchor="middle" class="none">no controller</text>
    </svg>
    <div class="legend"><span><i class="raw"></i>Stick</span><span><i class="out"></i>Sent to games</span><span><i class="dz"></i>Deadzone</span></div>
  </div>
</template>
<style scoped>
.sv { display: flex; flex-direction: column; align-items: center; gap: 6px; }
svg { width: 180px; height: 180px; }
.edge { fill: #101114; stroke: #3a3d44; stroke-width: 1; }
.max { fill: none; stroke: #5a5f6b; stroke-width: 0.6; stroke-dasharray: 2 2; }
.dz { fill: #e0463f22; stroke: #e0463f88; stroke-width: 0.6; }
.axis { stroke: #22252b; stroke-width: 0.5; }
.link { stroke: #ffffff44; stroke-width: 0.6; }
circle.raw { fill: #9aa0aa; }
circle.out { fill: var(--accent, #e0463f); stroke: #fff; stroke-width: 0.8; }
.none { fill: #6b6f78; font-size: 7px; }
.legend { display: flex; gap: 12px; font-size: 11.5px; color: #8b8f98; }
.legend i { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 4px; vertical-align: 0; }
.legend i.raw { background: #9aa0aa; } .legend i.out { background: var(--accent, #e0463f); } .legend i.dz { background: #e0463f55; border: 1px solid #e0463f88; }
</style>
