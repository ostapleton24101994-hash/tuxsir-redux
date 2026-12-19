// App state. Filled from the controller through the Rust side (tuxsir-core);
// falls back to sample data when no controller is connected.
import { reactive, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import sample from "./sample.json";
import type { Profile, Lights, SectionId } from "./types";

export const profile = reactive<Profile>(structuredClone(sample.profile) as unknown as Profile);
export const lights = reactive<Lights>(structuredClone(sample.lights) as unknown as Lights);
export const open = ref<SectionId | null>(null);

export interface Info {
  connected: boolean; connection: string; firmware: string; dongle_firmware: string | null;
  tested: boolean; active_profile: number; device: string; first_backup: string | null;
}
export const status = reactive({
  connected: false, busy: false, info: null as Info | null,
  activeProfile: 2, layer: "normal" as "normal" | "shift", saving: false,
  /** Plugged in, but no permission to open it (AppImage without the udev rule). */
  needsAccess: false,
  /** The pad is plugged in, but in PS4 or Switch mode: settings locked. */
  wrongMode: null as WrongMode | null,
  /** The settings on screen are the last ones read (kept while locked). */
  lastRead: false,
});
export interface WrongMode { mode: "ps4" | "switch"; via: "cable" | "dongle"; sure: boolean }

// User settings kept in the browser storage of the app window.
export const prefs = reactive({ allowUnconfirmed: localStorage.getItem("allowUnconfirmed") === "1" });
watch(() => prefs.allowUnconfirmed, (v) => localStorage.setItem("allowUnconfirmed", v ? "1" : "0"));

// Light preview: which keyframe the Lights panel is showing, and whether to animate.
export const lightsView = reactive({ kf: 0, play: true });

// Live input (sticks/triggers), polled only while a panel that shows it is open.
export interface Input { left: [number, number]; right: [number, number]; lt: number; rt: number; raw_left: [number, number]; raw_right: [number, number]; raw_lt: number; raw_rt: number; pressed: string[]; sent: string[] }
export const live = ref<Input | null>(null);
/** Connected, but no input reports for a while (nothing reads the gamepad channel). */
export const liveStale = ref(false);
let liveTimer: ReturnType<typeof setInterval> | undefined;
let liveAt = 0;
watch(open, (o) => {
  clearInterval(liveTimer);
  live.value = null;
  liveAt = Date.now();
  liveStale.value = false;
  if (o === "sticks" || o === "triggers" || o === "buttons" || o === "paddles") {
    liveTimer = setInterval(async () => {
      if (!status.connected) { live.value = null; liveStale.value = false; return; }
      const v = await invoke<Input | null>("input_state").catch(() => null);
      if (v) { live.value = v; liveAt = Date.now(); }
      liveStale.value = Date.now() - liveAt > 1500;
    }, 33);
  }
});

// Battery (from the Rust side's 5 s check of the input stream; null = unknown).
export const battery = reactive({ level: null as number | null, charging: false });
type Battery = { level: number | null; charging: boolean };
export async function watchBattery() {
  Object.assign(battery, await invoke<Battery>("battery_state").catch(() => ({ level: null, charging: false })));
  await listen<Battery>("battery", (e) => Object.assign(battery, e.payload));
}

// Toasts (bottom of the window).
export const toasts = ref<{ id: number; text: string; kind: "ok" | "err" | "info" }[]>([]);
let tid = 0;
export function toast(text: string, kind: "ok" | "err" | "info" = "info", ms = 4000) {
  const id = ++tid;
  toasts.value.push({ id, text, kind });
  setTimeout(() => (toasts.value = toasts.value.filter((t) => t.id !== id)), ms);
}

// ------------------------------------------------------------ controller

const profileRec = () => (status.layer === "shift" ? "shift" : String(status.activeProfile));
const sent: Record<string, string> = {}; // last JSON known to be on the pad, per record

function fill<T extends object>(target: T, data: unknown) {
  for (const k of Object.keys(target)) delete (target as Record<string, unknown>)[k];
  Object.assign(target, data);
}

async function loadRec(rec: string, target: object) {
  const v = await invoke<object>("load", { rec });
  sent[rec] = JSON.stringify(v);
  fill(target, v);
}

export async function reloadProfile() {
  await loadRec(profileRec(), profile);
}

export async function connect() {
  if (status.busy) return;
  status.busy = true;
  try {
    if (await invoke<boolean>("needs_access").catch(() => false)) throw new Error("no permission");
    const info = await invoke<Info>("connect");
    status.info = info;
    status.activeProfile = info.active_profile;
    status.layer = "normal";
    await reloadProfile();
    await loadRec("lights", lights);
    status.connected = true;
    status.lastRead = false;
    if (info.first_backup) toast(`First connect: full backup saved to ${info.first_backup}`, "ok", 8000);
    if (!info.tested) toast(`Firmware ${info.firmware} hasn't been tested with TuxSir Redux. Changes may not behave as expected.`, "err", 10000);
  } catch (e) {
    status.connected = false;
    if (await invoke<boolean>("needs_access").catch(() => false)) status.needsAccess = true;
    else toast(`Couldn't connect: ${e}`, "err");
  } finally {
    status.busy = false;
  }
}

/** Controller gone. `keep`: leave its last-read settings on screen (it only
 * switched to PS4 / Switch mode and will come back). */
function lost(keep = false) {
  status.connected = false;
  status.info = null;
  for (const k of Object.keys(timers)) { clearTimeout(timers[k]); delete pending[k]; }
  status.lastRead = keep;
  if (keep) return;
  fill(profile, structuredClone(sample.profile));
  fill(lights, structuredClone(sample.lights));
}

// Look for the controller every 3 s (no packets sent, just checks the device list).
export function startPolling() {
  const tick = async () => {
    const here = await invoke<boolean>("present").catch(() => false);
    if (!here) status.needsAccess = false;
    const wm = here ? null : await invoke<WrongMode | null>("wrong_mode").catch(() => null);
    const was = status.wrongMode;
    status.wrongMode = wm;
    if (here && !status.connected && !status.needsAccess) {
      await connect();
      if (was && status.connected) toast("Back in XInput mode · settings unlocked", "ok");
    } else if (!here && status.connected) {
      await invoke("disconnect");
      lost(!!wm);
      toast(wm ? `Controller switched to ${MODE_NAME[wm.mode]} mode · settings locked` : "Controller disconnected", "info");
    } else if (!here && !wm && status.lastRead) lost();
  };
  tick();
  setInterval(tick, 3000);
}

export const MODE_NAME = { ps4: "PS4", switch: "Switch" } as const;

// Changes made with button combos on the controller (profile switch, light
// slot, vibration, hair trigger, turbo...). The Rust side re-asks the active
// profile when needed; here we re-read whatever is on screen.
type PadChanged = { profile: number | null; records: string[] };
export async function watchPad() {
  await listen<PadChanged>("pad-changed", async (e) => {
    if (!status.connected) return;
    const { profile: p, records } = e.payload;
    const msgs: string[] = [];
    try {
      if (p !== null && p !== status.activeProfile) {
        status.activeProfile = p;
        status.layer = "normal";
        await reloadProfileFresh();
        msgs.push(`Profile ${p}`);
      } else if (records.includes(profileRec())) {
        await reloadProfileFresh();
        msgs.push("Settings");
      }
      if (records.includes("lights")) {
        clearTimeout(timers.lights); delete pending.lights;
        await loadRec("lights", lights);
        msgs.push("Lights");
      }
      if (msgs.length) toast(`${msgs.join(" and ")} changed on the controller`, "info", 2500);
    } catch (err) { toast(`Couldn't follow a change made on the controller: ${err}`, "err"); }
  });
}

/** Re-read the shown profile, dropping any edit not sent yet (the pad wins). */
async function reloadProfileFresh() {
  const rec = profileRec();
  clearTimeout(timers[rec]); delete pending[rec];
  await reloadProfile();
}

/** Install the controller-access rule (asks for the password), then connect. */
export async function setupAccess() {
  try {
    await invoke("setup_access");
    status.needsAccess = false;
    toast("Controller access set up", "ok");
    await connect();
  } catch (e) {
    toast(`Controller access: ${e}`, "err", 8000);
  }
}

export async function switchProfile(n: number) {
  if (!status.connected) { status.activeProfile = n; return; }
  await flush();
  try {
    status.activeProfile = await invoke<number>("switch_profile", { n });
    status.layer = "normal";
    await reloadProfile();
  } catch (e) { toast(`Couldn't switch profile: ${e}`, "err"); }
}

export async function setLayer(l: "normal" | "shift") {
  if (status.layer === l) return;
  await flush();
  status.layer = l;
  if (status.connected) await reloadProfile().catch((e) => toast(String(e), "err"));
}

// Live writes: any change is sent ~300 ms after the last edit.
const timers: Record<string, ReturnType<typeof setTimeout>> = {};
const pending: Record<string, () => Promise<void>> = {};

function schedule(rec: string, target: object) {
  const json = JSON.stringify(target);
  if (!status.connected || status.busy || sent[rec] === undefined || sent[rec] === json) return;
  clearTimeout(timers[rec]);
  pending[rec] = () => send(rec, target);
  timers[rec] = setTimeout(() => pending[rec]?.(), 300);
}

async function send(rec: string, target: object) {
  delete pending[rec];
  const json = JSON.stringify(target);
  if (sent[rec] === json) return;
  status.saving = true;
  try {
    await invoke("apply", { rec, settingsJson: JSON.parse(json), allowGuessed: prefs.allowUnconfirmed });
    sent[rec] = json;
  } catch (e) {
    toast(String(e), "err", 7000);
    await loadRec(rec, target).catch(() => lost());
  } finally {
    status.saving = false;
  }
}

/** Send anything still waiting (before switching profile/layer). */
export async function flush() {
  for (const rec of Object.keys(pending)) { clearTimeout(timers[rec]); await pending[rec]?.(); }
}

watch(profile, () => schedule(profileRec(), profile), { deep: true });
watch(lights, () => schedule("lights", lights), { deep: true });

// ------------------------------------------------------------ confirmed list

// Same list as tuxsir-core settings.rs: settings confirmed by capture or write.
const CONFIRMED = [
  "report_rate", "vibration.left", "vibration.right", "left_stick.**", "right_stick.**",
  "lt.**", "rt.**",
  "buttons.*.turbo", "buttons.*.turbo_hz", "buttons.*.map", "buttons.*.continuous",
  "macros.l4.**", "macros.r4.**", "motion.**",
  "lights.active_slot", "lights.audio_reactive", "lights.pick_up_to_wake", "lights.sleep_minutes",
  "lights.slots.*.speed", "lights.slots.*.brightness", "lights.slots.*.keyframes.*.*",
];
export function isConfirmed(path: string): boolean {
  const s = path.split(".");
  return CONFIRMED.some((pat) => {
    const p = pat.split(".");
    for (let i = 0; i < p.length; i++) {
      if (p[i] === "**") return true;
      if (s[i] === undefined || (p[i] !== "*" && p[i] !== s[i])) return false;
    }
    return p.length === s.length;
  });
}
