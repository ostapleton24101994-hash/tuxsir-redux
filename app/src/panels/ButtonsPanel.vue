<script setup lang="ts">
import { ref, computed } from "vue";
import { profile, status, setLayer, live } from "../store";
import ButtonTester from "../components/ButtonTester.vue";
import PadctlHint from "../components/PadctlHint.vue";
import { BUTTON_LABELS } from "../types";
import Seg from "../components/Seg.vue";
import ButtonEditor from "../components/ButtonEditor.vue";
import Field from "../components/Field.vue";
import Toggle from "../components/Toggle.vue";
const picked = ref("a");
const layer = computed({ get: () => status.layer, set: (v: "normal" | "shift") => setLayer(v) });
const order = ["lb", "rb", "view", "menu", "y", "x", "b", "a", "up", "down", "left", "right", "l3", "r3", "share", "home"];
</script>
<template>
  <Seg v-model="layer" :options="[{ v: 'normal', label: 'Normal layer' }, { v: 'shift', label: 'Shift layer' }]" small />
  <p v-if="layer === 'shift'" class="note">The shift layer is used while a button mapped to <b>Shift</b> is held.<span v-if="!status.connected"> (No controller: showing sample data.)</span></p>
  <div class="grid">
    <button v-for="n in order" :key="n" :class="{ on: picked === n, held: live?.pressed.includes(n), mapped: profile.buttons[n].map.length || profile.buttons[n].turbo }" @click="picked = n">
      {{ BUTTON_LABELS[n] }}
    </button>
  </div>
  <Field v-if="layer === 'normal'" label="Swap A/B and X/Y (Switch mode)" path="swap_abxy" inline help="Takes effect in Switch mode: swaps A with B and X with Y, so the buttons match the Nintendo labels instead of their positions. No effect in XInput mode. The same switch as holding M + A for 2 s on the controller. Not offered by GameSir Connect.">
    <Toggle v-model="profile.swap_abxy" />
  </Field>
  <p class="note">Any button can act as a controller button, keyboard key, numpad/media key or mouse action (up to 3 at once). Macros live on the back paddles: see <b>Back paddles</b>.</p>
  <PadctlHint />
  <ButtonTester />
  <div class="sub"><ButtonEditor :key="picked" v-model="profile.buttons[picked]" :name="picked" /></div>
</template>
<style scoped>
.grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
.grid button { padding: 8px 2px; font-size: 12.5px; position: relative; }
.grid button.held { box-shadow: 0 0 0 2px #3ecf6e inset; background: #3ecf6e33; }
.grid button.mapped::after { content: ""; position: absolute; top: 4px; right: 4px; width: 6px; height: 6px; border-radius: 50%; background: #e9b949; }
.sub { background: #1e2025; border: 1px solid #2c2f37; border-radius: 10px; padding: 12px; display: flex; flex-direction: column; gap: 12px; }
.note { margin: 0; font-size: 12px; color: #8b8f98; }
</style>
