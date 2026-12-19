<script setup lang="ts">
import { ref, computed } from "vue";
import { profile, live } from "../store";
import StickView from "../components/StickView.vue";
import Field from "../components/Field.vue";
import LiveHint from "../components/LiveHint.vue";
import Seg from "../components/Seg.vue";
import ShapingEditor from "../components/ShapingEditor.vue";
const side = ref<"left_stick" | "right_stick">("left_stick");
const raw = computed(() => live.value ? (side.value === "left_stick" ? live.value.raw_left : live.value.raw_right) : undefined);
const out = computed(() => live.value ? (side.value === "left_stick" ? live.value.left : live.value.right) : undefined);
// Distance from centre, 0-255, for the dot on the curve graph.
const mag = (v: [number, number]) => Math.min(255, Math.round(Math.hypot(v[0] - 128, v[1] - 128) * 2));
const curveDot = computed<[number, number] | null>(() => raw.value && out.value ? [mag(raw.value), mag(out.value)] : null);
</script>
<template>
  <Seg v-model="side" :options="[{ v: 'left_stick', label: 'Left stick' }, { v: 'right_stick', label: 'Right stick' }]" />
  <LiveHint />
  <Field label="Live position"><StickView :raw="raw" :out="out" :dz="profile[side].deadzone" /></Field>
  <Field label="Trajectory" :path="side + '.trajectory'">
    <Seg v-model="profile[side].trajectory" :options="[{ v: 'circle', label: 'Circle' }, { v: 'raw', label: 'Raw' }]" small />
  </Field>
  <ShapingEditor :key="side" v-model="profile[side]" :path="side" :live="curveDot" />
</template>
