<script setup lang="ts">
// Response curve: the pad stores 5 (x, y) points on 0-255 and joins them up.
// Presets/strength are what the app shows; in Custom the middle 3 points drag.
import { ref } from "vue";
import type { Curve } from "../types";
import Field from "./Field.vue";
import Seg from "./Seg.vue";
const props = defineProps<{ path: string; labels?: [string, string, string, string] }>();
const curve = defineModel<Curve>({ required: true });
const svg = ref<SVGSVGElement>();
let dragging = -1;
// Names as GameSir Connect shows them (they differ between sticks and triggers).
const names = props.labels ?? ["Linear", "Concave / convex", "S-curve", "Custom"];
const presets = ["linear", "accelerate", "s_curve", "custom"].map((v, i) => ({ v, label: names[i] }));
function move(e: PointerEvent) {
  if (dragging < 0 || !svg.value) return;
  const r = svg.value.getBoundingClientRect();
  const x = Math.round(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * 255);
  const y = Math.round(Math.min(1, Math.max(0, 1 - (e.clientY - r.top) / r.height)) * 255);
  const prev = curve.value.points[dragging - 1][0], next = curve.value.points[dragging + 1][0];
  curve.value.points[dragging] = [Math.min(Math.max(x, prev), next), y];
}
const X = (v: number) => (v / 255) * 100, Y = (v: number) => 100 - (v / 255) * 100;
void props;
</script>
<template>
  <Field label="Response curve" :path="path + '.preset'">
    <Seg v-model="curve.preset" :options="presets" small />
  </Field>
  <Field v-if="curve.preset === 'accelerate' || curve.preset === 's_curve'" label="Strength" :path="path + '.strength'" :value="curve.strength">
    <input type="range" min="0" max="100" v-model.number="curve.strength" />
  </Field>
  <svg ref="svg" viewBox="0 0 100 100" class="curve" @pointermove="move" @pointerup="dragging = -1" @pointerleave="dragging = -1">
    <path d="M25 0V100M50 0V100M75 0V100M0 25H100M0 50H100M0 75H100" class="grid" />
    <polyline :points="curve.points.map((p) => `${X(p[0])},${Y(p[1])}`).join(' ')" />
    <circle v-for="(p, i) in curve.points" :key="i" :cx="X(p[0])" :cy="Y(p[1])" :r="i > 0 && i < 4 ? 3.2 : 2"
      :class="{ drag: curve.preset === 'custom' && i > 0 && i < 4 }"
      @pointerdown="curve.preset === 'custom' && i > 0 && i < 4 && (dragging = i)" />
  </svg>
  <p class="note" v-if="curve.preset === 'custom'">Drag the middle points. Any curve is possible: the controller just joins the dots.</p>
  <p class="note" v-else>In the real app, changing presets recalculates the points the way GameSir Connect does.</p>
</template>
<style scoped>
.curve { width: 100%; aspect-ratio: 1.6; background: #101114; border: 1px solid #2a2d33; border-radius: 8px; touch-action: none; }
.grid { stroke: #22252b; stroke-width: 0.5; }
polyline { fill: none; stroke: var(--accent); stroke-width: 1.5; }
circle { fill: #fff; }
circle.drag { cursor: grab; fill: var(--accent); stroke: #fff; stroke-width: 0.8; }
.note { margin: 0; font-size: 12px; color: #8b8f98; }
</style>
