<script setup lang="ts">
// TuxSir Redux main window (design v3). Live: every change is written to the pad.
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from "vue";
import { listen } from "@tauri-apps/api/event";
import Controller from "./components/Controller.vue";
import { profile, lights, status, open, lightsView, toasts, startPolling, switchProfile, watchBattery, watchPad, watchUpdates, update, loadProfileNames, renameProfile, nameController, whitePad, history, undo, redo, setupAccess, MODE_NAME } from "./store";
import BatteryIcon from "./components/BatteryIcon.vue";
import NewController from "./components/NewController.vue";
import Dialogs, { type Dialog } from "./components/Dialogs.vue";
import HealthCheck from "./components/HealthCheck.vue";
import Calibrate from "./components/Calibrate.vue";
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
// Animated LED preview: blends through the slot's keyframes. The speed
// mapping is approximate (the pad's real timing isn't measured yet).
const now = ref(0);
let raf = 0;
const frame = (t: number) => { now.value = t; raf = requestAnimationFrame(frame); };
const rgb = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) || 0);
const hex = (c: number[]) => "#" + c.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, "0")).join("");
const LEDS = ["led1", "led2", "led3", "led4"] as const;
const leds = computed<[string, string, string, string]>(() => {
  const s = slot.value, kfs = s.keyframes;
  if (!s.brightness || !kfs.length) { const off = whitePad.value ? "#b3b7bf" : "#3a3d44"; return [off, off, off, off]; }
  let a = 0, b = 0, t = 0;
  if (open.value === "lights" && !lightsView.play) a = b = Math.min(lightsView.kf, kfs.length - 1);
  else if (kfs.length > 1) {
    const step = (21 - s.speed) * 110; // ms per keyframe
    const pos = (now.value / step) % kfs.length;
    a = Math.floor(pos); b = (a + 1) % kfs.length; t = pos - a;
  }
  const k = 0.3 + 0.7 * (s.brightness / 100); // keep dim settings visible on screen
  return LEDS.map((n) => {
    const x = rgb(kfs[a][n]), y = rgb(kfs[b][n]);
    return hex(x.map((v, i) => (v + (y[i] - v) * t) * k));
  }) as [string, string, string, string];
});
const dialog = ref<Dialog>(null);
// Renaming a profile: double-click its button, Enter saves, Escape cancels.
const naming = ref(0);
const nameDraft = ref("");
function startRename(n: number) { naming.value = n; nameDraft.value = status.profileNames[n - 1]; nextTick(() => (document.querySelector(".profiles input") as HTMLInputElement | null)?.select()); }
function endRename(save: boolean) { if (naming.value && save) renameProfile(naming.value, nameDraft.value); naming.value = 0; }
// Same for the controller's own name. Emptying it goes back to the made-up one.
const padDraft = ref<string | null>(null);
function startPadRename() { padDraft.value = status.info!.pad.custom ? status.info!.pad.name : ""; nextTick(() => (document.querySelector("input.cname") as HTMLInputElement | null)?.select()); }
function endPadRename(save: boolean) {
  const d = padDraft.value, p = status.info?.pad;
  padDraft.value = null;
  if (save && d !== null && p && d.trim() !== (p.custom ? p.name : "")) nameController(p.colour, d);
}
let unlisten: (() => void) | undefined;
onMounted(async () => {
  raf = requestAnimationFrame(frame);
  startPolling();
  watchBattery();
  watchPad();
  watchUpdates();
  loadProfileNames();
  unlisten = await listen("show-hints", () => (dialog.value = "hints"));
  window.addEventListener("keydown", onKey);
});
onUnmounted(() => { cancelAnimationFrame(raf); unlisten?.(); window.removeEventListener("keydown", onKey); });
// Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y, except while typing in a text box.
function onKey(e: KeyboardEvent) {
  if (!e.ctrlKey || e.altKey) return;
  const t = e.target as HTMLElement;
  if (t.isContentEditable || t.tagName === "TEXTAREA" || (t.tagName === "INPUT" && !["range", "checkbox", "radio", "color"].includes((t as HTMLInputElement).type))) return;
  const k = e.key.toLowerCase();
  if (k === "z" && !e.shiftKey) { e.preventDefault(); undo(); }
  else if ((k === "z" && e.shiftKey) || k === "y") { e.preventDefault(); redo(); }
}
// PS4 / Switch mode: nothing can be changed, so close any open panel.
const locked = computed(() => !!status.wrongMode);
watch(locked, (l) => { if (l) open.value = null; });
const MODE_COLOUR = { ps4: "#3b82f6", switch: "#e0463f" } as const;
const MODE_LIGHT = { ps4: "blue", switch: "red" } as const;

const connLabel = computed(() => {
  if (status.wrongMode) return `${MODE_NAME[status.wrongMode.mode]} mode · settings locked`;
  if (status.needsAccess) return "Controller found · access needed";
  if (!status.connected) return status.busy ? "Connecting…" : "No controller";
  const c = status.info?.connection ?? "";
  return c.startsWith("2.4") ? "2.4 GHz dongle" : "Wired USB";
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
  <div class="app" :class="{ panel: !!open, locked }">
    <div class="main">
      <header>
        <div class="brand"><img src="/logo.png" alt="" /><span>TuxSir Redux</span></div>
        <div class="profiles">
          <template v-for="n in 4" :key="n">
            <input v-if="naming === n" v-model="nameDraft" class="pname" maxlength="24" :placeholder="`Profile ${n}`"
              @keydown.enter="endRename(true)" @keydown.esc="endRename(false)" @blur="endRename(true)" />
            <button v-else :class="{ on: n === status.activeProfile }" :disabled="locked" title="Double-click to rename"
              @click="switchProfile(n)" @dblclick="startRename(n)"><span v-if="status.profileNames[n - 1]" class="pn">{{ n }}</span>{{ status.profileNames[n - 1] || `Profile ${n}` }}</button>
          </template>
        </div>
        <div class="status" :title="status.info ? status.info.device : 'Plug the controller in by USB or turn it on with the dongle, in XInput mode (hold View + Menu until the light is green)'"><span class="dot" :class="{ off: !status.connected && !locked, busy: status.saving }" :style="status.wrongMode ? { background: MODE_COLOUR[status.wrongMode.mode], boxShadow: `0 0 6px ${MODE_COLOUR[status.wrongMode.mode]}` } : undefined"></span><template v-if="status.connected && status.info"><input v-if="padDraft !== null" v-model="padDraft" class="pname cname" maxlength="32" :placeholder="status.info.pad.name" @keydown.enter="endPadRename(true)" @keydown.esc="endPadRename(false)" @blur="endPadRename(true)" /><b v-else class="padname" :title="`Firmware ${status.info.firmware}${status.info.dongle_firmware ? `, dongle ${status.info.dongle_firmware}` : ''}\nDouble-click to rename`" @dblclick="startPadRename">{{ status.info.pad.name }}</b> ·</template> {{ connLabel }}<BatteryIcon v-if="status.connected" /><button v-if="update" class="upd" :title="`TuxSir Redux ${update.version} is out`" @click="dialog = 'settings'">Update available</button><button class="gear" title="Settings & about" aria-label="Settings" @click="dialog = 'settings'">⚙</button></div>
      </header>

      <main :inert="locked">
        <div class="col">
          <section v-for="id in left" :key="id" class="card" :class="{ on: open === id }"
            @mouseenter="hovered = id" @mouseleave="hovered = null" @click="open = open === id ? null : id">
            <h3>{{ sections[id].title }}</h3><p>{{ sections[id].summary }}</p>
          </section>
        </div>
        <div class="centre">
          <div v-if="status.wrongMode" class="lockcard">
            <div class="lockhead"><span class="lockdot" :style="{ background: MODE_COLOUR[status.wrongMode.mode], boxShadow: `0 0 10px ${MODE_COLOUR[status.wrongMode.mode]}` }"></span>
              <h2 v-if="status.wrongMode.sure">Your Cyclone 2 is in {{ MODE_NAME[status.wrongMode.mode] }} mode</h2>
              <h2 v-else>A {{ status.wrongMode.mode === 'ps4' ? 'PlayStation' : 'Switch' }}-style controller is connected</h2>
            </div>
            <p v-if="!status.wrongMode.sure">If it's your Cyclone 2, it's in {{ MODE_NAME[status.wrongMode.mode] }} mode ({{ MODE_LIGHT[status.wrongMode.mode] }} light).</p>
            <p>Settings can only be changed in <b>XInput mode</b> (green light).</p>
            <div class="howto">
              <span class="pill">View</span><span class="plus">+</span><span class="pill">Menu</span>
              <span class="hold">hold 2 s, until the light is <b class="green">green</b></span>
            </div>
            <p class="small">Your settings still work in every mode. {{ status.lastRead ? "Shown below: the settings last read from the controller." : "" }}</p>
          </div>
          <Controller :white="whitePad" :highlight="highlight" :leds="leds" @pick="(z) => (open = z)" @hover="(z) => (hovered = z)" />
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
        <span class="spacer"></span>
        <span v-if="status.needsAccess" class="access">Controller found, but TuxSir Redux isn't allowed to open it yet. <button @click="setupAccess">Set up controller access</button><small>Installs a small rule (the same one the .deb and .rpm include) so your user can open the controller. Asks for your password once.</small></span>
        <span v-else-if="locked" class="sample">{{ status.lastRead ? "Last-read settings · locked until XInput mode" : "Locked until XInput mode" }}</span>
        <span v-else-if="!status.connected" class="sample">No controller · showing sample data, changes aren't sent</span>
        <span v-else class="sample live">{{ status.saving ? "Saving…" : "Live · changes save to the controller" }}</span>
        <button :disabled="!history.undo.length || locked" class="ic" title="Undo the last change (Ctrl+Z)" aria-label="Undo" @click="undo()">↶</button><button :disabled="!history.redo.length || locked" class="ic" title="Redo (Ctrl+Shift+Z)" aria-label="Redo" @click="redo()">↷</button><button @click="dialog = 'hints'">Shortcut hints</button><button @click="dialog = 'library'">Config library</button><button @click="dialog = 'backups'">Backups</button>
      </footer>
    </div>

    <aside v-if="open">
      <div class="phead">
        <h2>{{ sections[open].title }}</h2>
        <button class="close" @click="open = null" title="Close">×</button>
      </div>
      <div class="pbody"><component :is="sections[open].panel" :key="open" /></div>
    </aside>
    <NewController v-if="status.connected && status.info && !status.info.pad.asked && !locked && !dialog" :key="status.info.pad.id" />
    <Dialogs v-model="dialog" />
    <HealthCheck v-if="dialog === 'health'" @close="dialog = null" @calibrate="dialog = 'calibrate'" />
    <Calibrate v-if="dialog === 'calibrate'" @close="dialog = null" />
    <div class="toasts"><div v-for="t in toasts" :key="t.id" class="toast" :class="t.kind">{{ t.text }}</div></div>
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
.profiles button { max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pn { display: inline-grid; place-items: center; width: 17px; height: 17px; margin-right: 6px; border-radius: 50%; background: #0006; font-size: 11px; font-weight: 700; }
.pname { width: 130px; background: #24262c; color: #e6e7ea; border: 1px solid var(--accent, #e0463f); border-radius: 8px; padding: 0 10px; font: inherit; }
.status { font-size: 13px; opacity: 0.85; display: flex; align-items: center; gap: 6px; }
.padname { font-weight: 600; max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; cursor: text; }
.dot { width: 8px; height: 8px; border-radius: 50%; background: #3ecf6e; box-shadow: 0 0 6px #3ecf6e; transition: background 0.2s; }
.dot.off { background: #6b6f78; box-shadow: none; }
.dot.busy { background: #e9b949; box-shadow: 0 0 6px #e9b949; }
.gear { display: grid; place-items: center; width: 38px; height: 36px; margin-left: 6px; padding: 0; font-size: 23px; line-height: 1; color: #e6e7ea; }
.upd { padding: 2px 10px; font-size: 12px; border-color: #3ecf6e; color: #3ecf6e; background: #3ecf6e1a; }
.sample.live { color: #6fcf8e; }
.access { font-size: 13px; color: #e9b949; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.access small { color: #8b8f98; flex-basis: 100%; }
.locked main .card { opacity: 0.4; filter: grayscale(1); cursor: default; }
.locked main .card:hover { transform: none; border-color: #2c2f37; }
.locked .centre :deep(svg) { opacity: 0.35; filter: grayscale(1); }
.locked .rr { opacity: 0.4; pointer-events: none; }
.centre { position: relative; }
.lockcard { position: absolute; z-index: 5; max-width: 440px; background: #1c1e23f2; border: 1px solid #3a3d44; border-radius: 14px; padding: 20px 24px; box-shadow: 0 12px 40px #000a; text-align: center; }
.lockhead { display: flex; align-items: center; justify-content: center; gap: 10px; }
.lockhead h2 { margin: 0; font-size: 18px; }
.lockdot { width: 12px; height: 12px; border-radius: 50%; flex-shrink: 0; }
.lockcard p { margin: 10px 0 0; line-height: 1.45; color: #c8cbd2; }
.lockcard p.small { font-size: 12px; color: #8b8f98; }
.howto { display: flex; align-items: center; justify-content: center; gap: 8px; margin-top: 14px; flex-wrap: wrap; }
.pill { background: #2b2e35; border: 1px solid #4a4e58; border-radius: 999px; padding: 4px 14px; font-weight: 600; font-size: 13px; }
.plus { color: #8b8f98; }
.hold { font-size: 13px; color: #c8cbd2; }
.green { color: #3ecf6e; }
.toasts { position: fixed; left: 50%; bottom: 64px; transform: translateX(-50%); display: flex; flex-direction: column; gap: 8px; z-index: 30; pointer-events: none; }
.toast { background: #24262c; border: 1px solid #3a3d44; border-left: 4px solid #8b8f98; border-radius: 8px; padding: 9px 14px; font-size: 13px; max-width: 70vw; box-shadow: 0 6px 20px #0008; }
.toast.ok { border-left-color: #3ecf6e; }
.toast.err { border-left-color: var(--accent); }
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
footer .ic { font-size: 17px; line-height: 1; padding: 7px 11px; }
footer .ic:disabled { opacity: 0.4; cursor: default; }
.rr { display: flex; align-items: center; gap: 8px; }
.rr :deep(.seg) { width: 240px; }
.spacer { flex: 1; }
.sample { font-size: 12px; color: #8b8f98; }
aside { background: #17181bf5; border-left: 1px solid #2a2d33; display: grid; grid-template-rows: auto minmax(0, 1fr); min-height: 0; min-width: 0; }
.phead { display: flex; justify-content: space-between; align-items: center; padding: 16px 20px 8px; }
.phead h2 { margin: 0; font-size: 19px; }
.close { background: none; border: 0; color: #aaa; font-size: 24px; padding: 0 6px; }
.pbody { overflow-x: hidden; overflow-y: auto; padding: 8px 20px 24px; display: flex; flex-direction: column; gap: 14px; }
</style>
