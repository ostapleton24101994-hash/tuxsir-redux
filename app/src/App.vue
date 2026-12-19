<script setup lang="ts">
// TuxSir Redux main window (design v3). Sample data until wired to the pad.
import { ref, computed } from "vue";
import Controller from "./components/Controller.vue";
import { profile, lights, status, open } from "./store";
import type { SectionId, Zone } from "./types";
import SticksPanel from "./panels/SticksPanel.vue";
import TriggersPanel from "./panels/TriggersPanel.vue";
import ButtonsPanel from "./panels/ButtonsPanel.vue";
import PaddlesPanel from "./panels/PaddlesPanel.vue";
import MotionPanel from "./panels/MotionPanel.vue";
import VibrationPanel from "./panels/VibrationPanel.vue";
import LightsPanel from "./panels/LightsPanel.vue";
import Seg from "./components/Seg.vue";

const hovered = ref<SectionId | null>(null);
const ZONES: Zone[] = ["sticks", "triggers", "buttons", "paddles", "lights"];
const highlight = computed<Zone | null>(() => {
  const s = hovered.value ?? open.value;
  return s && (ZONES as string[]).includes(s) ? (s as Zone) : null;
});

const label = (k: string) => ({ left_stick: "stick", right_stick: "stick", direction_keys: "keys", mouse: "mouse" } as Record<string, string>)[k] ?? k;
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1).replace("_", "-");
const slot = computed(() => lights.slots[lights.active_slot - 1]);
const leds = computed<[string, string, string, string]>(() => {
  const k = slot.value.keyframes[0];
  return slot.value.brightness === 0 ? ["#3a3d44", "#3a3d44", "#3a3d44", "#3a3d44"] : [k.led1, k.led2, k.led3, k.led4];
});
const mapped = computed(() => Object.entries(profile.buttons).filter(([n, b]) => !["l4", "r4"].includes(n) && (b.map.length || b.turbo)).length);
const paddle = (n: "l4" | "r4") => profile.macros[n].enabled ? "macro" : profile.buttons[n].map.length ? profile.buttons[n].map.join("+").toUpperCase() : "normal";

const sections = computed(() => ({
  sticks: { title: "Sticks", summary: `Deadzone ${profile.left_stick.deadzone.initial}–${profile.left_stick.deadzone.max}% · ${cap(profile.left_stick.curve.preset)}`, panel: SticksPanel },
  triggers: { title: "Triggers", summary: `Deadzone ${profile.lt.deadzone.initial}–${profile.lt.deadzone.max}% · Hair trigger ${profile.lt.hair_trigger.mode}`, panel: TriggersPanel },
  motion: { title: "Motion (gyro)", summary: `Aim ${profile.motion.aim.activate} · Tilt ${profile.motion.tilt.activate} · → ${label(profile.motion.aim.output)}`, panel: MotionPanel },
  vibration: { title: "Vibration", summary: `Left ${profile.vibration.left}% · Right ${profile.vibration.right}%`, panel: VibrationPanel },
  buttons: { title: "Buttons", summary: mapped.value ? `${mapped.value} remapped / turbo` : "No remaps · Turbo off", panel: ButtonsPanel },
  paddles: { title: "Back paddles", summary: `L4 → ${paddle("l4")} · R4 → ${paddle("r4")}`, panel: PaddlesPanel },
  lights: { title: "Lights", summary: `Slot ${["I", "II", "III", "IV"][lights.active_slot - 1]} · ${slot.value.keyframes.length} keyframe(s) · ${slot.value.brightness ? slot.value.brightness + "%" : "off"}`, panel: LightsPanel },
}));
const left: SectionId[] = ["sticks", "triggers", "motion", "vibration"];
const right: SectionId[] = ["buttons", "paddles", "lights"];
const rates = [{ v: "250", label: "250 Hz" }, { v: "500", label: "500 Hz" }, { v: "1000", label: "1000 Hz" }];
</script>

<template>
  <div class="app" :class="{ panel: !!open }">
    <div class="main">
      <header>
        <div class="brand"><img src="/logo.png" alt="" /><span>TuxSir Redux</span></div>
        <div class="profiles">
          <button v-for="n in 4" :key="n" :class="{ on: n === status.activeProfile }" @click="status.activeProfile = n">Profile {{ n }}</button>
        </div>
        <div class="status"><span class="dot"></span>{{ status.connection }} · {{ status.battery }}%</div>
      </header>

      <main>
        <div class="col">
          <section v-for="id in left" :key="id" class="card" :class="{ on: open === id }"
            @mouseenter="hovered = id" @mouseleave="hovered = null" @click="open = open === id ? null : id">
            <h3>{{ sections[id].title }}</h3><p>{{ sections[id].summary }}</p>
          </section>
        </div>
        <div class="centre">
          <Controller :highlight="highlight" :leds="leds" @pick="(z) => (open = z)" @hover="(z) => (hovered = z)" />
        </div>
        <div class="col">
          <section v-for="id in right" :key="id" class="card" :class="{ on: open === id }"
            @mouseenter="hovered = id" @mouseleave="hovered = null" @click="open = open === id ? null : id">
            <h3>{{ sections[id].title }}</h3><p>{{ sections[id].summary }}</p>
          </section>
        </div>
      </main>

      <footer>
        <span class="rr">Report rate <Seg v-model="profile.report_rate" :options="rates" small /></span>
        <span class="fw">Firmware {{ status.firmware }}</span>
        <span class="spacer"></span>
        <span class="sample">Sample data · changes not sent</span>
        <button>Shortcut hints</button><button>Backup</button><button>Restore</button><button>Config library</button>
      </footer>
    </div>

    <aside v-if="open">
      <div class="phead">
        <h2>{{ sections[open].title }}</h2>
        <button class="close" @click="open = null" title="Close">×</button>
      </div>
      <div class="pbody"><component :is="sections[open].panel" :key="open" /></div>
    </aside>
  </div>
</template>

<style>
:root { color-scheme: dark; }
html, body, #app { margin: 0; height: 100%; overflow: hidden; font-family: system-ui, "Noto Sans", sans-serif; font-size: 14px; }
button, select, input[type=number] { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 7px 12px; font: inherit; cursor: pointer; }
button:hover:not(:disabled) { border-color: var(--accent); }
button.on { background: var(--accent); border-color: var(--accent); color: #fff; }
select { padding: 6px 8px; }
input[type=range] { accent-color: var(--accent); width: 100%; margin: 0; }
</style>

<style scoped>
.app { --accent: #e0463f; height: 100vh; display: grid; grid-template-columns: 1fr 0; background: radial-gradient(ellipse at 45% 40%, #2a1d1f, #121316 70%); color: #e6e7ea; transition: grid-template-columns 0.25s ease; overflow: hidden; }
.app.panel { grid-template-columns: 1fr minmax(360px, 30vw); }
.main { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; min-width: 0; min-height: 0; }
header, footer { display: flex; align-items: center; gap: 12px; padding: 10px 20px; flex-wrap: wrap; }
.brand { display: flex; align-items: center; gap: 10px; font-weight: 700; font-size: 16px; }
.brand img { height: 34px; }
.profiles { display: flex; gap: 6px; margin: 0 auto; }
.status { font-size: 13px; opacity: 0.85; display: flex; align-items: center; gap: 6px; }
.dot { width: 8px; height: 8px; border-radius: 50%; background: #3ecf6e; box-shadow: 0 0 6px #3ecf6e; }
main { display: grid; grid-template-columns: minmax(170px, 230px) minmax(0, 1fr) minmax(170px, 230px); gap: 18px; padding: 4px 20px; min-height: 0; }
.col { display: flex; flex-direction: column; gap: 12px; justify-content: center; overflow-y: auto; min-height: 0; padding: 4px 2px; }
.centre { min-height: 0; min-width: 0; display: flex; align-items: center; justify-content: center; }
.centre :deep(svg) { max-height: 100%; }
.card { background: #1c1e23cc; border: 1px solid #2c2f37; border-radius: 12px; padding: 13px 15px; cursor: pointer; transition: border-color 0.15s, transform 0.15s; flex-shrink: 0; }
.card:hover { border-color: #5a5f6b; transform: translateY(-1px); }
.card.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent) inset; }
.card h3 { margin: 0 0 5px; font-size: 15px; }
.card p { margin: 0; font-size: 12.5px; opacity: 0.75; line-height: 1.35; }
footer { font-size: 13px; }
.rr { display: flex; align-items: center; gap: 8px; }
.rr :deep(.seg) { width: 240px; }
.spacer { flex: 1; }
.sample { font-size: 12px; color: #8b8f98; }
aside { background: #17181bf5; border-left: 1px solid #2a2d33; display: grid; grid-template-rows: auto minmax(0, 1fr); min-height: 0; min-width: 0; }
.phead { display: flex; justify-content: space-between; align-items: center; padding: 16px 20px 8px; }
.phead h2 { margin: 0; font-size: 19px; }
.close { background: none; border: 0; color: #aaa; font-size: 24px; padding: 0 6px; }
.pbody { overflow-y: auto; padding: 8px 20px 24px; display: flex; flex-direction: column; gap: 14px; }
</style>
