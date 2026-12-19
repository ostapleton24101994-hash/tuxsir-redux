<script setup lang="ts">
// Settings shared by sticks and gyro: deadzones, curve, output, inverts...
import type { Shaping } from "../types";
import Field from "./Field.vue";
import Seg from "./Seg.vue";
import Toggle from "./Toggle.vue";
import DualRange from "./DualRange.vue";
import CurveEditor from "./CurveEditor.vue";
import KeyPicker from "./KeyPicker.vue";
const props = defineProps<{ path: string; live?: [number, number] | null }>();
const s = defineModel<Shaping>({ required: true });
const P = (k: string) => `${props.path}.${k}`;
const outputs = [
  { v: "left_stick", label: "Left stick" }, { v: "right_stick", label: "Right stick" },
  { v: "direction_keys", label: "Direction keys" }, { v: "mouse", label: "Mouse" },
];
</script>
<template>
  <Field label="Deadzone" :path="P('deadzone.initial')" :value="`${s.deadzone.initial} – ${s.deadzone.max}%`"><DualRange v-model="s.deadzone" /></Field>
  <Field label="Anti-deadzone" :path="P('anti_deadzone.initial')" :value="`${s.anti_deadzone.initial} – ${s.anti_deadzone.max}%`"><DualRange v-model="s.anti_deadzone" /></Field>
  <CurveEditor v-model="s.curve" :path="P('curve')" :live="live" />
  <Field label="Output" :path="P('output')"><Seg v-model="s.output" :options="outputs" small /></Field>
  <Field v-if="s.output === 'mouse'" label="Mouse speed (DPI)" :path="P('mouse_dpi')" :value="s.mouse_dpi"><input type="range" min="1" max="100" v-model.number="s.mouse_dpi" /></Field>
  <template v-if="s.output === 'direction_keys'">
    <Field label="Direction keys" :path="P('direction_keys')">
      <div class="dk">
        <label v-for="d in (['up','down','left','right','centre'] as const)" :key="d"><span>{{ d }}</span><KeyPicker v-model="s.direction_keys[d]" allow-none /></label>
      </div>
    </Field>
  </template>
  <Field label="X / Y sensitivity balance" :path="P('xy_scale')" :value="s.xy_scale === 50 ? 'even' : s.xy_scale < 50 ? 'more horizontal' : 'more vertical'">
    <input type="range" min="0" max="100" v-model.number="s.xy_scale" />
  </Field>
  <Field label="Invert X" :path="P('invert_x')" inline><Toggle v-model="s.invert_x" /></Field>
  <Field label="Invert Y" :path="P('invert_y')" inline><Toggle v-model="s.invert_y" /></Field>
</template>
<style scoped>
.dk { display: grid; gap: 6px; }
.dk label { display: grid; grid-template-columns: 60px 1fr; align-items: center; font-size: 12.5px; color: #aeb2ba; text-transform: capitalize; }
</style>
