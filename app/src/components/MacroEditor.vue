<script setup lang="ts">
// Macro on a back paddle: a list of key presses with hold and gap times.
import type { Macro } from "../types";
import Field from "./Field.vue";
import Toggle from "./Toggle.vue";
import Seg from "./Seg.vue";
import KeyPicker from "./KeyPicker.vue";
const props = defineProps<{ path: string }>();
const m = defineModel<Macro>({ required: true });
const MAX = 29;
const trig = [{ v: "short", label: "Single press" }, { v: "long", label: "Long press" }];
void props;
</script>
<template>
  <Field label="Macro" :path="path + '.enabled'" inline><Toggle v-model="m.enabled" /></Field>
  <template v-if="m.enabled">
    <Field label="Runs on" :path="path + '.long_press'">
      <Seg :model-value="m.long_press ? 'long' : 'short'" @update:model-value="(v) => (m.long_press = v === 'long')" :options="trig" small />
    </Field>
    <Field label="Repeat while held" :path="path + '.repeat'" inline><Toggle v-model="m.repeat" /></Field>
    <Field label="Steps" :path="path + '.actions'" :value="`${m.actions.length} / ${MAX}`">
      <div class="steps">
        <div class="hdr"><span>#</span><span>Press</span><span>Hold ms</span><span>Then wait ms</span><span></span></div>
        <div v-for="(a, i) in m.actions" :key="i" class="step">
          <span>{{ i + 1 }}</span>
          <KeyPicker v-model="a.key" />
          <input type="number" min="0" max="65535" v-model.number="a.hold_ms" />
          <input type="number" min="0" max="65535" v-model.number="a.gap_ms" />
          <button class="x" @click="m.actions.splice(i, 1)">×</button>
        </div>
        <KeyPicker v-if="m.actions.length < MAX" :model-value="undefined" @update:model-value="(v) => v && m.actions.push({ key: v, hold_ms: 100, gap_ms: 100 })" label="+ Add step" />
      </div>
    </Field>
  </template>
</template>
<style scoped>
.steps { display: grid; gap: 6px; }
.hdr, .step { display: grid; grid-template-columns: 18px 1fr 64px 64px 28px; gap: 6px; align-items: center; font-size: 12px; }
.hdr { color: #8b8f98; }
input[type=number] { width: 100%; }
.x { padding: 4px 0; }
.add { justify-self: start; background: transparent; }
</style>
