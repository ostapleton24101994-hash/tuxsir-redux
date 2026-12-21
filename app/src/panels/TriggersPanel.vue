<script setup lang="ts">
import { ref, computed } from "vue";
import { profile, live, toast } from "../store";
import Field from "../components/Field.vue";
import LiveHint from "../components/LiveHint.vue";
import Seg from "../components/Seg.vue";
import DualRange from "../components/DualRange.vue";
import CurveEditor from "../components/CurveEditor.vue";
import CopySide from "../components/CopySide.vue";
const side = ref<"lt" | "rt">("lt");
const raw = computed(() => live.value ? (side.value === "lt" ? live.value.raw_lt : live.value.raw_rt) : null);
const out = computed(() => live.value ? (side.value === "lt" ? live.value.lt : live.value.rt) : null);
const pc = (v: number | null) => v === null ? 0 : Math.round((v / 255) * 100);
const modes = [{ v: "off", label: "Off" }, { v: "adaptive", label: "Adaptive" }, { v: "fixed", label: "Fixed" }];
const other = computed(() => (side.value === "lt" ? "rt" : "lt"));
function copyAcross() {
  profile[other.value] = JSON.parse(JSON.stringify(profile[side.value]));
  toast(`Copied ${side.value.toUpperCase()} to ${other.value.toUpperCase()} (Ctrl+Z to undo)`, "ok");
}
</script>
<template>
  <Seg v-model="side" :options="[{ v: 'lt', label: 'LT' }, { v: 'rt', label: 'RT' }]" />
  <CopySide :from="side.toUpperCase()" :to="other.toUpperCase()" @copy="copyAcross" />
  <div :key="side" class="stack">
    <LiveHint />
    <Field label="Live position" :value="raw === null ? 'no controller' : `pressed ${pc(raw)}% · sends ${pc(out)}%`">
      <div class="bars">
        <small>Pressed</small>
        <div class="meter">
          <span class="dz" :style="{ left: 0, width: profile[side].deadzone.initial + '%' }"></span>
          <span class="dz" :style="{ left: profile[side].deadzone.max + '%', right: 0 }"></span>
          <span v-if="profile[side].hair_trigger.mode !== 'off'" class="ht" :style="{ left: profile[side].hair_trigger.initial + '%', width: (profile[side].hair_trigger.max - profile[side].hair_trigger.initial) + '%' }"></span>
          <i class="raw" :style="{ width: pc(raw) + '%' }"></i>
        </div>
        <small>Sent to games</small>
        <div class="meter"><i class="out" :style="{ width: pc(out) + '%' }"></i></div>
      </div>
      <div class="legend"><span><i class="dz"></i>Deadzone</span><span v-if="profile[side].hair_trigger.mode !== 'off'"><i class="ht"></i>Hair trigger range</span></div>
    </Field>
    <Field label="Deadzone" :path="side + '.deadzone.initial'" :value="`${profile[side].deadzone.initial} – ${profile[side].deadzone.max}%`"><DualRange v-model="profile[side].deadzone" /></Field>
    <Field label="Anti-deadzone" :path="side + '.anti_deadzone.initial'" :value="`${profile[side].anti_deadzone.initial} – ${profile[side].anti_deadzone.max}%`"><DualRange v-model="profile[side].anti_deadzone" /></Field>
    <Field label="Hair trigger" :path="side + '.hair_trigger.mode'"><Seg v-model="profile[side].hair_trigger.mode" :options="modes" small /></Field>
    <Field v-if="profile[side].hair_trigger.mode !== 'off'" label="Hair trigger range" :path="side + '.hair_trigger.initial'"
      :value="`${profile[side].hair_trigger.initial} – ${profile[side].hair_trigger.max}%`">
      <DualRange v-model="profile[side].hair_trigger" />
    </Field>
    <CurveEditor v-model="profile[side].curve" :path="side + '.curve'" :live="raw === null ? null : [raw, out ?? 0]" />
  </div>
</template>
<style scoped>
.stack { display: contents; }
.meter { position: relative; height: 18px; background: #101114; border: 1px solid #2a2d33; border-radius: 6px; overflow: hidden; }
.meter span, .meter i, .meter b { position: absolute; top: 0; bottom: 0; }
.meter .dz { background: #e0463f26; }
.meter .ht { top: 12px; background: #e9b94988; }
.meter i.raw { left: 0; background: #9aa0aa55; border-right: 2px solid #9aa0aa; }
.meter i.out { left: 0; background: #e0463f88; border-right: 2px solid var(--accent); }
.bars { display: grid; grid-template-columns: 92px 1fr; gap: 6px 8px; align-items: center; }
.bars small { color: #8b8f98; font-size: 12px; }
.legend { display: flex; flex-wrap: wrap; gap: 12px; font-size: 11.5px; color: #8b8f98; }
.legend i { display: inline-block; width: 10px; height: 8px; border-radius: 2px; margin-right: 4px; }
.legend i.raw { background: #9aa0aa; } .legend i.out { background: var(--accent); } .legend i.dz { background: #e0463f55; } .legend i.ht { background: #e9b949; }
</style>
