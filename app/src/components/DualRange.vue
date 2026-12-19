<script setup lang="ts">
// Two-ended range (initial .. max), 0-100.
import type { Range } from "../types";
const model = defineModel<Range>({ required: true });
function setLo(v: number) { model.value.initial = Math.min(v, model.value.max); }
function setHi(v: number) { model.value.max = Math.max(v, model.value.initial); }
</script>
<template>
  <div class="dual">
    <div class="track"><i :style="{ left: model.initial + '%', right: 100 - model.max + '%' }"></i></div>
    <input type="range" min="0" max="100" :value="model.initial" @input="setLo(+($event.target as HTMLInputElement).value)" />
    <input type="range" min="0" max="100" :value="model.max" @input="setHi(+($event.target as HTMLInputElement).value)" />
  </div>
</template>
<style scoped>
.dual { position: relative; height: 22px; }
.track { position: absolute; top: 9px; left: 0; right: 0; height: 4px; border-radius: 2px; background: #2a2d33; }
.track i { position: absolute; top: 0; bottom: 0; background: var(--accent); border-radius: 2px; }
input { position: absolute; inset: 0; width: 100%; margin: 0; background: none; pointer-events: none; -webkit-appearance: none; appearance: none; }
input::-webkit-slider-thumb { pointer-events: all; -webkit-appearance: none; width: 16px; height: 16px; border-radius: 50%; background: #fff; border: 3px solid var(--accent); cursor: pointer; }
input::-webkit-slider-runnable-track { background: none; }
</style>
