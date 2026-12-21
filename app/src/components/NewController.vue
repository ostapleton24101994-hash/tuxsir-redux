<script setup lang="ts">
// Shown the first time a controller connects: pick its colour, type a name, or
// skip (it keeps the simple name it already got). Picking a colour shows it on
// the drawing behind straight away.
import { ref, computed, onMounted, onUnmounted } from "vue";
import { status, nameController, colourPreview } from "../store";
import { SWATCH } from "../types";
const pad = computed(() => status.info!.pad);
const colour = ref(pad.value.colour);
const name = ref("");
const saving = ref(false);
function pick(c: string) { colour.value = colour.value === c ? "" : c; colourPreview.value = colour.value; }
async function done(save: boolean) {
  if (saving.value) return;
  saving.value = true;
  await nameController(save ? colour.value : "", save ? name.value : "");
  saving.value = false;
}
const esc = (e: KeyboardEvent) => { if (e.key === "Escape") done(false); };
onMounted(() => window.addEventListener("keydown", esc));
onUnmounted(() => { window.removeEventListener("keydown", esc); colourPreview.value = null; });
</script>
<template>
  <div class="veil">
    <div class="box" role="dialog" aria-labelledby="nc-title">
      <h2 id="nc-title">New controller connected</h2>
      <p class="ok">✓ Its settings are backed up</p>
      <p class="q">What colour is it?</p>
      <div class="colours">
        <button v-for="c in pad.colours" :key="c" :class="{ on: colour === c }" @click="pick(c)"><i :style="{ background: SWATCH[c] ?? '#888' }"></i>{{ c }}</button>
      </div>
      <label class="q" for="nc-name">Or give it a name of your own</label>
      <input id="nc-name" v-model="name" maxlength="32" :placeholder="colour ? `${pad.model} (${colour})` : pad.name" @keydown.enter="done(true)" />
      <div class="foot">
        <small>You can change this later in Settings.</small>
        <button class="ghost" :disabled="saving" @click="done(false)">Skip</button>
        <button class="on" :disabled="saving || (!colour && !name.trim())" @click="done(true)">Save</button>
      </div>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: #0006; display: grid; place-items: end center; padding-bottom: 9vh; z-index: 19; }
.box { width: min(440px, 92vw); background: #1a1b1f; border: 1px solid #3a3d44; border-radius: 14px; padding: 18px 22px; box-shadow: 0 20px 60px #000a; display: flex; flex-direction: column; gap: 10px; box-sizing: border-box; }
h2 { margin: 0; font-size: 19px; }
p { margin: 0; }
.ok { color: #6fcf8e; font-size: 13px; }
.q { font-size: 13.5px; color: #c9ccd3; margin-top: 4px; }
.colours { display: flex; gap: 8px; }
.colours button { flex: 1; display: flex; align-items: center; justify-content: center; gap: 8px; }
.colours i { width: 16px; height: 16px; border-radius: 50%; border: 1px solid #7a7e88; }
input { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 8px 10px; font: inherit; }
.foot { display: flex; align-items: center; gap: 8px; margin-top: 6px; }
.foot small { flex: 1; color: #8b8f98; font-size: 12px; }
.ghost { background: transparent; }
button:disabled { opacity: 0.45; cursor: default; }
</style>
