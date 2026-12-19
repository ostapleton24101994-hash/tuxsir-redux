<script setup lang="ts">
import { computed } from "vue";
import { lights, lightsView } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
import Toggle from "../components/Toggle.vue";
const slot = computed(() => lights.slots[lights.active_slot - 1]);
const kf = computed({ get: () => Math.min(lightsView.kf, slot.value.keyframes.length - 1), set: (v: number) => (lightsView.kf = v) });
const ledNames = [["led1", "1 · Left grip"], ["led2", "2 · Home ring"], ["led3", "3 · Right grip"], ["led4", "4 · Under Home"]] as const;
const presets = [
  { v: "flow", label: "Flow" }, { v: "rainbow", label: "Rainbow", disabled: true }, { v: "pulse", label: "Pulse", disabled: true },
  { v: "standoff", label: "Standoff", disabled: true }, { v: "alarm", label: "Alarm", disabled: true }, { v: "off", label: "Off" },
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
  <Field label="Presets">
    <Seg :model-value="''" :options="presets" small />
    <span class="note">Rainbow, Pulse, Standoff and Alarm need one capture each before they can be offered.</span>
  </Field>
  <Field :label="`Keyframes (${slot.keyframes.length} / 5)`" :path="`lights.slots.${lights.active_slot}.keyframes`">
    <div class="kfs">
      <button v-for="(_, i) in slot.keyframes" :key="i" :class="{ on: kf === i }" @click="kf = i">{{ i + 1 }}</button>
      <button class="ghost" :disabled="slot.keyframes.length >= 5" @click="addKf">+</button>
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
