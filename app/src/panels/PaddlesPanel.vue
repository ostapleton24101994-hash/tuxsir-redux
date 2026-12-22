<script setup lang="ts">
import { ref } from "vue";
import { profile } from "../store";
import Seg from "../components/Seg.vue";
import ButtonEditor from "../components/ButtonEditor.vue";
import MacroEditor from "../components/MacroEditor.vue";
import ButtonTester from "../components/ButtonTester.vue";
import PadctlHint from "../components/PadctlHint.vue";
const side = ref<"l4" | "r4">("l4");
</script>
<template>
  <Seg v-model="side" :options="[{ v: 'l4', label: 'L4' }, { v: 'r4', label: 'R4' }]" />
  <PadctlHint />
  <ButtonTester />
  <div :key="side" class="sub"><ButtonEditor v-model="profile.buttons[side]" :name="side" /></div>
  <div :key="side + 'm'" class="sub"><MacroEditor v-model="profile.macros[side]" :path="'macros.' + side" /></div>
  <p class="note">Saving a macro turns the paddle's normal mapping off, like GameSir Connect does.</p>
</template>
<style scoped>
.sub { background: #1e2025; border: 1px solid #2c2f37; border-radius: 10px; padding: 12px; display: flex; flex-direction: column; gap: 12px; }
.note { margin: 0; font-size: 12px; color: #8b8f98; }
</style>
