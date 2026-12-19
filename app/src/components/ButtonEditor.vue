<script setup lang="ts">
// One button: remap (up to 3 targets), turbo, continuous.
import { computed } from "vue";
import type { Button } from "../types";
import { BUTTON_LABELS } from "../types";
import Field from "./Field.vue";
import Toggle from "./Toggle.vue";
import KeyPicker from "./KeyPicker.vue";
const props = defineProps<{ name: string }>();
const b = defineModel<Button>({ required: true });
const P = (k: string) => `buttons.${props.name}.${k}`;
const turboOn = computed({ get: () => b.value.turbo, set: (v) => { b.value.turbo = v; if (v && !b.value.turbo_hz) b.value.turbo_hz = 15; } });
</script>
<template>
  <h4>{{ BUTTON_LABELS[name] ?? name }}</h4>
  <Field label="Acts as" :path="P('map')">
    <div class="maps">
      <p v-if="!b.map.length" class="normal">Normal ({{ BUTTON_LABELS[name] ?? name }})</p>
      <div v-for="(_, i) in b.map" :key="i" class="maprow">
        <KeyPicker v-model="b.map[i]" />
        <button class="x" title="Remove" @click="b.map.splice(i, 1)">×</button>
      </div>
      <KeyPicker v-if="b.map.length < 3" :model-value="undefined" @update:model-value="(v) => v && b.map.push(v)" :label="b.map.length ? '+ Also press another (up to 3)' : 'Remap…'" />
    </div>
  </Field>
  <Field label="Turbo" :path="P('turbo')" inline><Toggle v-model="turboOn" /></Field>
  <Field v-if="b.turbo" label="Turbo speed" :path="P('turbo_hz')" :value="`${b.turbo_hz} Hz`"><input type="range" min="1" max="30" v-model.number="b.turbo_hz" /></Field>
  <Field label="Continuous trigger" :path="P('continuous')" inline><Toggle v-model="b.continuous" /></Field>
</template>
<style scoped>
h4 { margin: 4px 0; font-size: 16px; }
.maps { display: grid; gap: 6px; }
.maprow { display: grid; grid-template-columns: 1fr auto; gap: 6px; }
.normal { margin: 0; font-size: 13px; color: #8b8f98; }
.x { padding: 4px 10px; }
.add { justify-self: start; background: transparent; }
</style>
