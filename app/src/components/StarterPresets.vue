<script setup lang="ts">
// Ready-made setups at the top of the Config library (presets/ in the repo):
// the starters, and the ones people shared.
import { computed, onMounted, reactive, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { status, prefs, toast, flush, reloadAfterLoad, profileLabel, lights } from "../store";
import { neededDeadzone, type Past } from "../health";

const PARTS = [["sticks", "Sticks"], ["triggers", "Triggers"], ["gyro", "Gyro"], ["paddles", "Back paddles"], ["lights", "Lights"]] as const;
type PartId = (typeof PARTS)[number][0];
interface Part { text: string; extra_deadzone?: number; set?: Record<string, unknown>; keyframes?: Record<string, string>[] }
type Preset = { id: string; name: string; about: string; game?: string; by?: string } & Record<PartId, Part | null>;

const working = defineModel<boolean>("working", { required: true });
const presets = ref<Preset[]>([]);
const lists = computed(() => [
  { title: "Starter presets", items: presets.value.filter((p) => !p.id.startsWith("community/")) },
  { title: "Community presets", items: presets.value.filter((p) => p.id.startsWith("community/")) },
]);
const subtitle = (p: Preset) => [p.game && `For ${p.game}`, p.about, p.by && `shared by ${p.by}`].filter(Boolean).join(" · ");
const openId = ref("");
const picked = reactive<Record<PartId, boolean>>({ sticks: true, triggers: true, gyro: true, paddles: false, lights: false });
const into = ref(String(status.activeProfile));
/** The deadzone each stick needs, from the newest health check of this pad. */
const need = ref<[number, number] | null>(null);
const STANDARD = 8; // tuxsir-core preset.rs

onMounted(async () => {
  presets.value = await invoke<Preset[]>("list_presets").catch(() => []);
  const last = (await invoke<Past[]>("health_history").catch(() => [] as Past[])).pop();
  if (last?.left.steady && last.right.steady) need.value = [neededDeadzone(last.left), neededDeadzone(last.right)];
});

function toggle(p: Preset) {
  openId.value = openId.value === p.id ? "" : p.id;
  Object.assign(picked, { sticks: true, triggers: true, gyro: true, paddles: false, lights: false });
  into.value = String(status.activeProfile);
}
const chosen = (p: Preset) => PARTS.map(([id]) => id).filter((id) => p[id] && picked[id]);

function deadzones(p: Preset): string {
  const s = p.sticks!, dz = (n: 0 | 1) => (need.value?.[n] ?? STANDARD) + (s.extra_deadzone ?? 0);
  const which = [s.set?.left_stick && `left ${dz(0)}%`, s.set?.right_stick && `right ${dz(1)}%`].filter(Boolean).join(", ");
  return `Deadzone: ${which}${need.value ? ", from your last health check" : ". A health check would fit it to your sticks"}`;
}
const slotName = computed(() => ["I", "II", "III", "IV"][lights.active_slot - 1]);

async function load(p: Preset) {
  const rec = into.value, parts = chosen(p);
  const where = parts.every((x) => x === "lights") ? `light slot ${slotName.value}` : profileLabel(Number(rec));
  const shown = (r: string) => r === "lights" || (r === String(status.activeProfile) && status.layer === "normal");
  working.value = true;
  try {
    await flush();
    const done = await invoke<{ changed: string[]; backup: string | null }>("preset_load", { id: p.id, rec, parts, need: need.value, allowGuessed: prefs.allowUnconfirmed });
    await reloadAfterLoad(done.changed.filter(shown), done.changed.every(shown) ? `${p.name} preset` : `${p.name} lights`);
    if (!done.changed.length) toast(`${p.name} already matches ${where}`, "ok");
    else toast(`Loaded ${p.name} into ${where}${done.changed.every(shown) ? " (Ctrl+Z to undo)" : ". The old settings are in Backups."}`, "ok", 6000);
    openId.value = "";
  } catch (e) {
    toast(String(e), "err", 8000);
    // It may have stopped halfway: show what's really on the controller.
    if (status.connected) await reloadAfterLoad([rec, "lights"].filter(shown)).catch(() => {});
  } finally { working.value = false; }
}
</script>

<template>
  <template v-for="l in lists" :key="l.title">
  <h3 class="sec">{{ l.title }}</h3>
  <p v-if="!l.items.length" class="none">None yet. You can share one of yours below.</p>
  <div v-for="p in l.items" :key="p.id" class="preset" :class="{ open: openId === p.id }">
    <button class="head" :aria-expanded="openId === p.id" @click="toggle(p)">
      <span><b>{{ p.name }}</b><small>{{ subtitle(p) }}</small></span><i aria-hidden="true">{{ openId === p.id ? "▴" : "▾" }}</i>
    </button>
    <div v-if="openId === p.id" class="body">
      <label v-for="[id, label] in PARTS" :key="id" class="part" :class="{ none: !p[id] }">
        <input type="checkbox" :checked="!!p[id] && picked[id]" :disabled="!p[id] || working" @change="picked[id] = ($event.target as HTMLInputElement).checked" />
        <span><b>{{ label }}<i v-if="id === 'lights' && p.lights" class="dot" :style="{ background: p.lights.keyframes![0].led1 }"></i></b>
          <small>{{ p[id]?.text ?? "Nothing in this preset" }}</small>
          <small v-if="id === 'sticks' && p.sticks">{{ deadzones(p) }}</small>
          <template v-if="id === 'lights' && p.lights"><small>Goes into light slot {{ slotName }}. All four profiles share the lights</small></template>
        </span>
      </label>
      <div class="go">
        <small>Anything not ticked stays as it is. Your current settings are backed up first.</small>
        <select v-model="into" :disabled="working" aria-label="Which profile to load it into"><option v-for="n in 4" :key="n" :value="String(n)">{{ profileLabel(n) }}</option></select>
        <button :disabled="!status.connected || working || !chosen(p).length" :title="status.connected ? '' : 'Connect the controller first'" @click="load(p)">Load</button>
      </div>
    </div>
  </div>
  </template>
</template>

<style scoped>
.sec { margin: 6px 0 0; font-size: 12.5px; text-transform: uppercase; letter-spacing: 0.06em; color: #8b8f98; }
p.none { margin: 0; font-size: 12.5px; color: #8b8f98; }
.preset { background: #202227; border: 1px solid #2c2f37; border-radius: 10px; }
.preset.open { border-color: #454954; }
.head { width: 100%; display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 12px; background: none; border: 0; text-align: left; }
.head span, .part span { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.head i { color: #8b8f98; font-style: normal; }
small { color: #8b8f98; font-size: 12px; font-weight: 400; }
.body { display: flex; flex-direction: column; gap: 10px; padding: 4px 12px 12px; }
.part { display: flex; align-items: flex-start; gap: 10px; font-size: 13.5px; cursor: pointer; }
.part input { margin: 2px 0 0; width: 16px; height: 16px; accent-color: var(--accent); flex-shrink: 0; }
.part.none { opacity: 0.45; cursor: default; }
.dot { display: inline-block; width: 11px; height: 11px; margin-left: 7px; border-radius: 50%; vertical-align: -1px; }
.go { display: flex; align-items: center; gap: 8px; padding-top: 10px; border-top: 1px solid #2c2f37; }
.go small { flex: 1; }
.go select { max-width: 190px; background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 6px 8px; font: inherit; }
</style>
