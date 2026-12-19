<script setup lang="ts">
// Response curve: the pad stores 5 (x, y) points on 0-255 and joins them up.
// Presets/strength are what the app shows; in Custom the middle 3 points drag.
import { ref } from "vue";
import type { Curve } from "../types";
import Field from "./Field.vue";
import Seg from "./Seg.vue";
const props = defineProps<{ path: string; labels?: [string, string, string, string]; live?: [number, number] | null }>();
const curve = defineModel<Curve>({ required: true });
const svg = ref<SVGSVGElement>();
let dragging = -1;
// Names as GameSir Connect shows them (they differ between sticks and triggers).
const names = props.labels ?? ["Linear", "Concave / convex", "S-curve", "Custom"];
const presets = ["linear", "accelerate", "s_curve", "custom"].map((v, i) => ({ v, label: names[i] }));
// GameSir Connect computes the 5 points from preset + strength; the pad only
// stores the points. Shapes at strength 100 are taken from captures 011-017;
// 50 is a straight line and below 50 bends the other way (mirrored).
type P = [number, number];
const AT100: Record<string, P[]> = {
  accelerate: [[94, 23], [176, 79], [232, 161]],
  s_curve: [[40, 77], [128, 128], [215, 179]],
};
function pointsFor(preset: string, strength: number): P[] | null {
  if (preset === "custom") return null;
  if (preset === "linear") return [[0, 0], [64, 64], [128, 128], [191, 191], [255, 255]];
  const t = (strength - 50) / 50;
  const mid = AT100[preset].map(([x, y]): P => {
    const a = Math.abs(t);
    const py = Math.round(x + (y - x) * a); // slide from the diagonal towards the strength-100 shape
    return t >= 0 ? [x, py] : [py, x];
  });
  return [[0, 0], ...mid, [255, 255]];
}
function recompute() {
  const p = pointsFor(curve.value.preset, curve.value.strength);
  if (p) curve.value.points = p;
}
function setPreset(v?: string | number) {
  if (typeof v !== "string") return;
  curve.value.preset = v;
  if ((v === "accelerate" || v === "s_curve") && !curve.value.strength) curve.value.strength = 100;
  recompute();
}
function setStrength(e: Event) {
  curve.value.strength = Number((e.target as HTMLInputElement).value);
  recompute();
}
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
    <Seg :model-value="curve.preset" @update:model-value="setPreset" :options="presets" small />
  </Field>
  <Field v-if="curve.preset === 'accelerate' || curve.preset === 's_curve'" label="Strength" :path="path + '.strength'" :value="curve.strength">
    <input type="range" min="0" max="100" :value="curve.strength" @input="setStrength" />
  </Field>
  <svg ref="svg" viewBox="0 0 100 100" class="curve" @pointermove="move" @pointerup="dragging = -1" @pointerleave="dragging = -1">
    <path d="M25 0V100M50 0V100M75 0V100M0 25H100M0 50H100M0 75H100" class="grid" />
    <polyline :points="curve.points.map((p) => `${X(p[0])},${Y(p[1])}`).join(' ')" />
    <circle v-for="(p, i) in curve.points" :key="i" :cx="X(p[0])" :cy="Y(p[1])" :r="i > 0 && i < 4 ? 3.2 : 2"
      :class="{ drag: curve.preset === 'custom' && i > 0 && i < 4 }"
      @pointerdown="curve.preset === 'custom' && i > 0 && i < 4 && (dragging = i)" />
    <circle v-if="live" :cx="X(live[0])" :cy="Y(live[1])" r="2.6" class="live" />
  </svg>
  <p class="note" v-if="curve.preset === 'custom'">Drag the middle points. Any curve is possible: the controller just joins the dots.</p>
  <p class="note" v-else-if="curve.preset !== 'linear'">Strength 50 is a straight line; above bends one way, below the other.</p>
</template>
<style scoped>
.curve { width: 100%; aspect-ratio: 1.6; background: #101114; border: 1px solid #2a2d33; border-radius: 8px; touch-action: none; }
.grid { stroke: #22252b; stroke-width: 0.5; }
polyline { fill: none; stroke: var(--accent); stroke-width: 1.5; }
circle { fill: #fff; }
circle.live { fill: #3ecf6e; stroke: #fff; stroke-width: 0.6; pointer-events: none; }
circle.drag { cursor: grab; fill: var(--accent); stroke: #fff; stroke-width: 0.8; }
.note { margin: 0; font-size: 12px; color: #8b8f98; }
</style>
