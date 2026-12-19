<script setup lang="ts">
import { computed } from "vue";
import { lights, lightsView } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
import Toggle from "../components/Toggle.vue";
const slot = computed(() => lights.slots[lights.active_slot - 1]);
const kf = computed({ get: () => Math.min(lightsView.kf, slot.value.keyframes.length - 1), set: (v: number) => (lightsView.kf = v) });
const ledNames = [["led1", "1 · Left grip"], ["led2", "2 · Home ring"], ["led3", "3 · Right grip"], ["led4", "4 · Under Home"]] as const;
// Presets are just ready-made keyframes + speed (PROTOCOL.md, capture 099).
const k = (a: string, b: string, c: string, d: string) => ({ led1: a, led2: b, led3: c, led4: d });
const FLOW = [
  k("#00ff00", "#ff0000", "#ffff00", "#ff0000"), k("#0000ff", "#ff8000", "#00ff80", "#ffff00"), k("#800080", "#ffff00", "#0000ff", "#00ff00"),
  k("#ff0000", "#14ff01", "#ff0000", "#0000ff"), k("#ff0000", "#000fff", "#808000", "#ff0080"),
];
const OFF = [k("#000000", "#000000", "#000000", "#000000")];
const all = (c: string) => k(c, c, c, c);
const RAINBOW = ["#ff0000", "#ffa500", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ff00ff", "#ff0000"].map(all);
const PULSE = [k("#8000ff", "#ff00c8", "#8000ff", "#ff0000"), k("#0080ff", "#0080ff", "#0080ff", "#000000")];
const STANDOFF = [k("#0040ff", "#ffffff", "#ff0500", "#ff0500")];
const ALARM = ["#ff0000", "#000000", "#ff0000", "#000000", "#000000", "#000000"].map(all);
// Captures 099 (Flow), 113 (Rainbow), 114 (Pulse), 115 (Standoff), 116 (Alarm), 101 (Off).
const PRESETS: Record<string, { kfs: typeof FLOW; speed: number }> = {
  flow: { kfs: FLOW, speed: 17 }, rainbow: { kfs: RAINBOW, speed: 10 }, pulse: { kfs: PULSE, speed: 5 },
  standoff: { kfs: STANDOFF, speed: 10 }, alarm: { kfs: ALARM, speed: 18 }, off: { kfs: OFF, speed: 10 },
};
const preset = computed({
  get: () => Object.keys(PRESETS).find((p) => PRESETS[p].speed === slot.value.speed && JSON.stringify(PRESETS[p].kfs) === JSON.stringify(slot.value.keyframes)) ?? "",
  set: (p: string) => { const x = PRESETS[p]; if (!x) return; slot.value.keyframes = structuredClone(x.kfs); slot.value.speed = x.speed; kf.value = 0; },
});
const presets = [
  { v: "flow", label: "Flow" }, { v: "rainbow", label: "Rainbow" }, { v: "pulse", label: "Pulse" },
  { v: "standoff", label: "Standoff" }, { v: "alarm", label: "Alarm" }, { v: "off", label: "Off" },
];
function addKf() { if (slot.value.keyframes.length < 5) { slot.value.keyframes.push({ ...slot.value.keyframes[kf.value] }); kf.value = slot.value.keyframes.length - 1; } }
function delKf() { if (slot.value.keyframes.length > 1) { slot.value.keyframes.splice(kf.value, 1); kf.value = Math.max(0, kf.value - 1); } }
const kfPath = computed(() => `lights.slots.${lights.active_slot}.keyframes.${kf.value + 1}.led1`);
</script>
<template>
  <Field label="Animation slot (M + left stick ←/→ on the pad)" path="lights.active_slot">
    <Seg v-model="lights.active_slot" @update:model-value="kf = 0" :options="[1, 2, 3, 4].map((n) => ({ v: n, label: ['I', 'II', 'III', 'IV'][n - 1] }))" />
  </Field>
  <p v-if="!slot.brightness" class="off">Brightness is 0 on this slot, so the lights are off. Turn <b>Brightness</b> up to see the colours.</p>
  <Field label="Preview on the controller" inline>
    <span class="play"><small>{{ lightsView.play ? "Animating" : `Showing keyframe ${kf + 1}` }}</small><Toggle v-model="lightsView.play" /></span>
  </Field>
  <Field label="Presets" :path="`lights.slots.${lights.active_slot}.keyframes.1.led1`">
    <Seg v-model="preset" :options="presets" small />
  </Field>
  <Field :label="`Keyframes (${slot.keyframes.length} / 8)`" :path="`lights.slots.${lights.active_slot}.keyframes.1.led1`">
    <div class="kfs">
      <button v-for="(_, i) in slot.keyframes" :key="i" :class="{ on: kf === i }" @click="kf = i">{{ i + 1 }}</button>
      <button class="ghost" :disabled="slot.keyframes.length >= 8" @click="addKf">+</button>
      <button class="ghost" :disabled="slot.keyframes.length <= 1" @click="delKf">−</button>
    </div>
  </Field>
  <Field :label="`LED colours · keyframe ${kf + 1}`" :path="kfPath">
    <div class="leds">
      <label v-for="[k, n] in ledNames" :key="k">
        <input type="color" v-model="slot.keyframes[kf][k]" />
        <small>{{ n }}</small>
      </label>
    </div>
  </Field>
  <Field label="Brightness" :path="`lights.slots.${lights.active_slot}.brightness`" :value="slot.brightness"><input type="range" min="0" max="100" v-model.number="slot.brightness" /></Field>
  <Field label="Speed" :path="`lights.slots.${lights.active_slot}.speed`" :value="slot.speed"><input type="range" min="1" max="20" v-model.number="slot.speed" /></Field>
  <Field label="Audio reactive" path="lights.audio_reactive" inline><Toggle v-model="lights.audio_reactive" /></Field>
  <Field label="Pick up to wake" path="lights.pick_up_to_wake" inline><Toggle v-model="lights.pick_up_to_wake" /></Field>
  <Field label="Sleep when inactive for" path="lights.sleep_minutes" inline>
    <select v-model.number="lights.sleep_minutes"><option :value="10">10 min</option><option :value="20">20 min</option></select>
  </Field>
</template>
<style scoped>
.kfs { display: flex; gap: 6px; }
.kfs button { width: 38px; padding: 6px 0; }
.ghost { background: transparent; }
.leds { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; text-align: center; }
.leds label { display: flex; flex-direction: column; align-items: center; gap: 4px; cursor: pointer; }
.leds input[type=color] { width: 40px; height: 40px; padding: 0; border: 2px solid #3a3d44; border-radius: 50%; overflow: hidden; background: none; cursor: pointer; }
.leds input[type=color]::-webkit-color-swatch-wrapper { padding: 0; }
.leds input[type=color]::-webkit-color-swatch { border: none; border-radius: 50%; }
.leds small { font-size: 11px; color: #aeb2ba; }
.play { display: flex; align-items: center; gap: 8px; }
.play small { color: #8b8f98; }
.off { margin: 0; padding: 8px 10px; border-radius: 8px; background: #3a2f1a; color: #e9b949; font-size: 12.5px; }
.note { font-size: 12px; color: #8b8f98; }
</style>
