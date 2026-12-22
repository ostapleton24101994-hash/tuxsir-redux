<script setup lang="ts">
// Turn the profile on screen into a community preset: pick parts, name it,
// then a filled-in form opens on GitHub. Checked by tuxsir-core's share.rs.
import { computed, reactive, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { profile, status, toast, profileLabel } from "../store";
import { neededDeadzone, type Past } from "../health";

const PARTS = [["sticks", "Sticks"], ["triggers", "Triggers"], ["gyro", "Gyro"], ["paddles", "Back paddles"], ["lights", "Light colour"]] as const;
type PartId = (typeof PARTS)[number][0];
type Part = { text: string; keyframes?: Record<string, string>[] };
type Preset = { name: string; about: string; game: string | null } & Record<PartId, Part | null>;

const open = ref(false);
const draft = ref<Preset | null>(null);
const blocked = ref<Partial<Record<PartId, string>>>({});
const picked = reactive<Record<PartId, boolean>>({ sticks: true, triggers: true, gyro: true, paddles: true, lights: false });
const form = reactive({ name: "", game: "", about: "", colour: "#ff0000" });
const FORM = "https://github.com/owens2410/tuxsir-redux/issues/new?template=share_preset.yml";

async function toggle() {
  open.value = !open.value;
  if (!open.value) return;
  try {
    const last = (await invoke<Past[]>("health_history").catch(() => [] as Past[])).pop();
    const need = last?.left.steady && last.right.steady ? [neededDeadzone(last.left), neededDeadzone(last.right)] : null;
    const d = await invoke<{ preset: Preset; blocked: [PartId, string][] }>("preset_draft", { settingsJson: JSON.parse(JSON.stringify(profile)), need });
    draft.value = d.preset;
    blocked.value = Object.fromEntries(d.blocked);
  } catch (e) { open.value = false; toast(`Couldn't read this profile: ${e}`, "err"); }
}
const usable = (id: PartId) => !!draft.value?.[id] && picked[id];
const ready = computed(() => form.name.trim() && form.game.trim() && form.about.trim() && PARTS.some(([id]) => id !== "lights" && usable(id)));

async function share() {
  const d = draft.value!, p: Record<string, unknown> = { name: form.name.trim(), about: form.about.trim(), game: form.game.trim() };
  for (const [id] of PARTS) p[id] = usable(id) ? d[id] : null;
  if (usable("lights")) p.lights = { ...d.lights, keyframes: [{ led1: form.colour, led2: form.colour, led3: form.colour, led4: form.colour }] };
  try {
    const text = await invoke<string>("preset_text", { preset: p });
    await openUrl(`${FORM}&title=${encodeURIComponent(`Preset: ${p.name}`)}&preset=${encodeURIComponent(text)}`);
    toast("The form is open in your browser. Press the green button there to send it.", "ok", 8000);
    open.value = false;
  } catch (e) { toast(`Couldn't share it: ${e}`, "err", 8000); }
}
</script>

<template>
  <div class="share" :class="{ open }">
    <button class="head" :disabled="!status.connected || status.layer === 'shift'" :aria-expanded="open" @click="toggle">
      <span><b>Share {{ profileLabel(status.activeProfile) }} as a community preset</b><small>{{ status.layer === "shift" ? "Go back to the normal layer first" : "Opens a filled-in form on GitHub" }}</small></span><i aria-hidden="true">{{ open ? "▴" : "▾" }}</i>
    </button>
    <div v-if="open && draft" class="body">
      <div class="names">
        <input v-model="form.name" maxlength="40" placeholder="Name, e.g. Bug hunter" aria-label="Name" />
        <input v-model="form.game" maxlength="40" placeholder="Game, e.g. Helldivers 2" aria-label="Game" />
        <input v-model="form.about" maxlength="100" class="wide" placeholder="What's good about it, in one line" aria-label="What's good about it" />
      </div>
      <label v-for="[id, label] in PARTS" :key="id" class="part" :class="{ none: !draft[id] }">
        <input type="checkbox" :checked="usable(id)" :disabled="!draft[id]" @change="picked[id] = ($event.target as HTMLInputElement).checked" />
        <span><b>{{ label }}</b><small>{{ draft[id]?.text ?? blocked[id] }}</small></span>
        <input v-if="id === 'lights'" v-model="form.colour" type="color" aria-label="Light colour" @input="picked.lights = true" />
      </label>
      <div class="go">
        <small>Shared presets are public, and credited to your GitHub name. You can check everything on GitHub before sending it.</small>
        <button :disabled="!ready" @click="share">Continue on GitHub</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.share { background: #202227; border: 1px solid #2c2f37; border-radius: 10px; }
.share.open { border-color: #454954; }
.head { width: 100%; display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 12px; background: none; border: 0; text-align: left; }
.head span, .part span { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.head i { color: #8b8f98; font-style: normal; }
small { color: #8b8f98; font-size: 12px; font-weight: 400; }
.body { display: flex; flex-direction: column; gap: 10px; padding: 4px 12px 12px; }
.names { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.names input { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 7px 10px; font: inherit; min-width: 0; }
.names .wide { grid-column: 1 / -1; }
.part { display: flex; align-items: flex-start; gap: 10px; font-size: 13.5px; cursor: pointer; }
.part input[type="checkbox"] { margin: 2px 0 0; width: 16px; height: 16px; accent-color: var(--accent); flex-shrink: 0; }
.part input[type="color"] { width: 34px; height: 28px; padding: 0; border: 1px solid #353841; border-radius: 6px; background: none; cursor: pointer; }
.part.none { opacity: 0.55; cursor: default; }
.go { display: flex; align-items: center; gap: 12px; padding-top: 10px; border-top: 1px solid #2c2f37; }
.go small { flex: 1; }
.go button { flex-shrink: 0; }
</style>
