<script setup lang="ts">
import { ref } from "vue";
import { profile } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
import DualRange from "../components/DualRange.vue";
import CurveEditor from "../components/CurveEditor.vue";
const side = ref<"lt" | "rt">("lt");
const modes = [{ v: "off", label: "Off" }, { v: "adaptive", label: "Adaptive" }, { v: "fixed", label: "Fixed" }];
</script>
<template>
  <Seg v-model="side" :options="[{ v: 'lt', label: 'LT' }, { v: 'rt', label: 'RT' }]" />
  <div :key="side" class="stack">
    <Field label="Live position" value="0%"><div class="meter"><i style="width: 0%"></i></div></Field>
    <Field label="Deadzone" :path="side + '.deadzone.initial'" :value="`${profile[side].deadzone.initial} – ${profile[side].deadzone.max}%`"><DualRange v-model="profile[side].deadzone" /></Field>
    <Field label="Anti-deadzone" :path="side + '.anti_deadzone.initial'" :value="`${profile[side].anti_deadzone.initial} – ${profile[side].anti_deadzone.max}%`"><DualRange v-model="profile[side].anti_deadzone" /></Field>
    <Field label="Hair trigger" :path="side + '.hair_trigger.mode'"><Seg v-model="profile[side].hair_trigger.mode" :options="modes" small /></Field>
    <Field v-if="profile[side].hair_trigger.mode !== 'off'" label="Hair trigger range" :path="side + '.hair_trigger.initial'"
      :value="`${profile[side].hair_trigger.initial} – ${profile[side].hair_trigger.max}%`">
      <DualRange v-model="profile[side].hair_trigger" />
    </Field>
    <CurveEditor v-model="profile[side].curve" :path="side + '.curve'" />
  </div>
</template>
<style scoped>
.stack { display: contents; }
.meter { height: 8px; background: #101114; border-radius: 4px; overflow: hidden; }
.meter i { display: block; height: 100%; background: var(--accent); }
</style>
