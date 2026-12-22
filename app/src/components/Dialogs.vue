<script setup lang="ts">
// Footer dialogs: shortcut hints, restore a backup, config library, settings/about.
import { ref, watch, computed, nextTick } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import shortcuts from "../../../data/shortcuts.json";
import { status, prefs, toast, connect, reloadAfterLoad, flush, profileLabel, nameController, whitePad, update, type Update } from "../store";
import Toggle from "./Toggle.vue";
import Seg from "./Seg.vue";
import KeyGlyph from "./KeyGlyph.vue";
import MiniPad from "./MiniPad.vue";
import StarterPresets from "./StarterPresets.vue";
import SharePreset from "./SharePreset.vue";

export type Dialog = "hints" | "backups" | "library" | "settings" | "health" | "calibrate" | "diagnostics" | null;
const dialog = defineModel<Dialog>({ required: true });

interface FileEntry { name: string; path: string; kind: string; modified: string; firmware: string; pad: string; pad_name: string }
const files = ref<FileEntry[]>([]);
const autostart = ref(false);
const trayColour = ref("theme");
const notifyProfile = ref(true);
const updateAuto = ref(true);
const checking = ref(false);
const trayChoice = computed(() => (["theme", "#ffffff", "#000000"].includes(trayColour.value) ? trayColour.value : "custom"));
const version = ref("");
const saveName = ref("");
const saveWhat = ref<"profile" | "lights">("profile");
const working = ref(false);
const report = ref<string[]>([]);

interface Hint {
  combo: string; does: string; status: string;
  keys?: string[]; hold?: string | boolean; taps?: number; then?: string[]; dots?: string[]; note?: string;
}
interface Group { name: string; icon?: string; items: Hint[] }
const groups = shortcuts.groups as unknown as Group[];
const hovered = ref<Hint | null>(null);
const litKeys = computed(() => [...(hovered.value?.keys ?? []), ...(hovered.value?.then ?? [])]);
// Group icons: 24×24 line drawings.
const ICON: Record<string, string> = {
  modes: "M4 8 H17 L13.5 4.5 M20 16 H7 L10.5 19.5",
  profiles: "M12 3.5 L21 8 L12 12.5 L3 8 Z M3 12 L12 16.5 L21 12 M3 16 L12 20.5 L21 16",
  lights: "M9 17 H15 M10 20.5 H14 M12 3 A6 6 0 0 1 15.5 13.9 V15 H8.5 V13.9 A6 6 0 0 1 12 3 Z",
  sticks: "M12 14 V7 M12 7 m-3.5 0 a3.5 3.5 0 1 0 7 0 a3.5 3.5 0 1 0 -7 0 M5 17 Q5 14 8 14 H16 Q19 14 19 17 V18.5 Q19 20.5 17 20.5 H7 Q5 20.5 5 18.5 Z",
  turbo: "M13.5 2.5 L5 13.5 H11.5 L10.5 21.5 L19 10.5 H12.5 Z",
  paddles: "M7 4 H17 Q19 4 19 6 V14 L13 20.5 Q12 21.5 11 20.5 L5 14 V6 Q5 4 7 4 Z M9 9 H15",
  calibration: "M12 2.5 V6.5 M12 17.5 V21.5 M2.5 12 H6.5 M17.5 12 H21.5 M12 12 m-6 0 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0 M12 12 m-1.2 0 a1.2 1.2 0 1 0 2.4 0 a1.2 1.2 0 1 0 -2.4 0",
  pairing: "M7 7.5 L17 16.5 L12 21 V3 L17 7.5 L7 16.5",
  power: "M12 3 V11 M7.2 6.2 A7.5 7.5 0 1 0 16.8 6.2",
};
const profileRec = computed(() => (status.layer === "shift" ? "shift" : String(status.activeProfile)));

watch(dialog, async (d) => {
  files.value = [];
  report.value = [];
  if (d === "diagnostics") await makeDiagnostics();
  if (d === "backups") await listBackups();
  if (d === "library") files.value = await invoke<FileEntry[]>("list_library");
  if (d === "settings") {
    autostart.value = await invoke<boolean>("autostart_get");
    trayColour.value = await invoke<string>("tray_colour_get");
    notifyProfile.value = await invoke<boolean>("notify_profile_get");
    updateAuto.value = await invoke<boolean>("update_auto_get");
    canInstall.value = await invoke<boolean>("update_can_install");
    version.value = await getVersion();
  }
});

async function setAutostart(v?: boolean) {
  const on = !!v;
  try { await invoke("autostart_set", { on }); autostart.value = on; }
  catch (e) { toast(`Couldn't change autostart: ${e}`, "err"); }
}

async function setNotifyProfile(v?: boolean) {
  const on = !!v;
  try { await invoke("notify_profile_set", { on }); notifyProfile.value = on; }
  catch (e) { toast(`Couldn't change that: ${e}`, "err"); }
}

async function setUpdateAuto(v?: boolean) {
  const on = !!v;
  try { await invoke("update_auto_set", { on }); updateAuto.value = on; }
  catch (e) { toast(`Couldn't change that: ${e}`, "err"); }
}

async function checkUpdate() {
  checking.value = true;
  try {
    update.value = await invoke<Update | null>("update_check");
    if (!update.value) toast("You have the newest version", "ok");
  } catch (e) { toast(`Update check: ${e}`, "err"); }
  finally { checking.value = false; }
}

// Install update: download, check, password, then restart.
const canInstall = ref(false);
const installing = ref<"" | "busy" | "done">("");
const percent = ref(0);
listen<number>("update-progress", (e) => (percent.value = e.payload));
async function installUpdate() {
  if (!confirm(`Install TuxSir Redux ${update.value?.version}?\n\nIt's downloaded from GitHub and checked first. Your desktop may ask for your password. Your controller's settings aren't touched.`)) return;
  installing.value = "busy"; percent.value = 0;
  try { await flush(); await invoke("update_install"); installing.value = "done"; }
  catch (e) {
    installing.value = "";
    if (e === "cancelled") toast("Nothing was installed", "info");
    else toast(`Couldn't install the update: ${e}`, "err", 10000);
  }
}
async function restartApp() {
  try { await flush(); await invoke("update_restart"); }
  catch (e) { toast(String(e), "err", 10000); }
}

async function setTrayColour(c: string) {
  if (c === "custom") c = trayChoice.value === "custom" ? trayColour.value : "#3ecf6e";
  try { await invoke("tray_colour_set", { colour: c }); trayColour.value = c; }
  catch (e) { toast(`Couldn't change the tray icon colour: ${e}`, "err"); }
}

// Diagnostic report: shown in full before anything is copied or saved.
const diag = ref("");
async function makeDiagnostics() {
  diag.value = "";
  try { diag.value = await invoke<string>("diagnostic_report"); }
  catch (e) { toast(`Couldn't make the report: ${e}`, "err"); }
}
async function copyDiagnostics() {
  // In a code block, so GitHub shows it as it is here.
  const text = "```\n" + diag.value + "```\n";
  try { await navigator.clipboard.writeText(text); }
  catch {
    const t = Object.assign(document.createElement("textarea"), { value: text });
    document.body.append(t); t.select();
    const ok = document.execCommand("copy");
    t.remove();
    if (!ok) { toast("Couldn't copy it. Use Save as a file instead.", "err"); return; }
  }
  toast("Copied. Paste it into your bug report.", "ok");
}
async function saveDiagnostics() {
  try { toast(`Saved to ${await invoke<string>("save_report", { kind: "diagnostic", text: diag.value })}`, "ok", 7000); }
  catch (e) { toast(`Couldn't save the report: ${e}`, "err"); }
}

// The backup picked in the dropdown (the newest, until another is chosen).
const chosen = ref("");
const picked = computed(() => files.value.find((f) => f.path === chosen.value));
async function listBackups() {
  files.value = await invoke<FileEntry[]>("list_backups");
  chosen.value = files.value[0]?.path ?? "";
}
/** Why a backup was made, from the name the app gave it; otherwise its own name. */
function backupTitle(f: FileEntry): string {
  const n = f.name.replace(/-\d{8}-\d{6}$/, "");
  const rec = (x: string) => x.replace(/^profile(\d)$/, "profile $1").replace(/^shift$/, "the shift layer").replace(/^lights$/, "the lights");
  if (n === f.name) return n; // renamed, or made by hand
  if (n === "backup") return "Backup";
  if (n === "first-backup") return "First backup";
  if (n === "before-restore") return "Before a restore";
  const m = n.match(/^before-(load|copy-to)-(.+)$/);
  return m ? `Before ${m[1] === "load" ? "loading into" : "copying to"} ${rec(m[2])}` : n;
}
// Keep the end of the log in view.
const logBox = ref<HTMLElement | null>(null);
watch(report, () => nextTick(() => logBox.value?.scrollTo(0, logBox.value.scrollHeight)));

async function restore(f: FileEntry) {
  const what = f.kind === "all" ? "the whole backup (all 4 profiles, shift layer and lights)" : `the saved settings (${contents(f)})`;
  const fw = status.info?.firmware;
  const warn = f.firmware && fw && f.firmware !== fw ? `\n\nCareful: this backup was made on firmware ${f.firmware}, and the controller now has ${fw}. It will probably work, but it hasn't been checked for every version.` : "";
  const here = status.info?.pad;
  const other = f.pad && here && f.pad !== here.id ? `\n\nThis backup is from another controller: "${f.pad_name || "unnamed"}". You're about to put its settings on "${here.name}".` : "";
  if (!confirm(`Restore "${backupTitle(f)}" from ${f.modified}?\n\nThis writes ${what} back to the controller. Its current settings are saved to a new backup first.${other}${warn}`)) return;
  working.value = true;
  report.value = [];
  try {
    await flush();
    report.value = await invoke<string[]>("restore", { path: f.path });
    toast("Restore finished and checked", "ok");
    files.value = await invoke<FileEntry[]>("list_backups");
    await invoke("disconnect");
    status.connected = false;
    await connect();
  } catch (e) {
    report.value = String(e).split("\n");
    toast("Restore stopped: see the report", "err", 8000);
  } finally { working.value = false; }
}

/** What a backup holds: "everything", or "profile 2, lights". */
const contents = (f: FileEntry) => (f.kind === "all" ? "everything" : f.kind.replace(/profile(\d)/g, "profile $1").replace("shift", "shift layer"));

async function runBackup() {
  working.value = true;
  report.value = ["Backing up…"];
  try {
    await flush();
    report.value = await invoke<string[]>("backup");
    toast("Backup saved", "ok");
    await listBackups();
  } catch (e) {
    report.value = [...report.value, `Stopped: ${e}`];
    toast("Backup failed: see the report", "err", 8000);
  } finally { working.value = false; }
}

async function librarySave() {
  try {
    await flush();
    const rec = saveWhat.value === "lights" ? "lights" : profileRec.value;
    const p = await invoke<string>("library_save", { rec, name: saveName.value });
    toast(`Saved to ${p}`, "ok");
    saveName.value = "";
    files.value = await invoke<FileEntry[]>("list_library");
  } catch (e) { toast(String(e), "err"); }
}

// Where each library file goes: what's on screen, unless picked in its dropdown.
const target = ref<Record<string, string>>({});
const targetOf = (f: FileEntry) => (f.kind === "lights" ? "lights" : target.value[f.path] ?? profileRec.value);

async function libraryLoad(f: FileEntry) {
  const into = targetOf(f);
  const where = into === "lights" ? "the lights" : into === "shift" ? "the shift layer" : profileLabel(Number(into));
  // Undo only covers what's on screen; anything else comes back through Restore.
  const shown = into === "lights" || into === profileRec.value;
  if (!confirm(`Load "${f.name}" into ${where}?\n\nThis replaces its current settings on the controller. They're saved to a backup first${shown ? ", and Undo brings them back" : " (see Backups)"}.`)) return;
  working.value = true;
  try {
    await flush();
    const saved = await invoke<string | null>("library_load", { path: f.path, rec: into, allowGuessed: prefs.allowUnconfirmed });
    if (shown) await reloadAfterLoad([into]);
    if (!saved) toast(`"${f.name}" already matches ${where}`, "ok");
    else toast(`Loaded "${f.name}" into ${where}${shown ? " (Ctrl+Z to undo)" : ". Its old settings are in Backups."}`, "ok", 6000);
  } catch (e) {
    toast(String(e), "err", 8000);
    // It may have stopped halfway: show what's really on the controller.
    if (shown && status.connected) await reloadAfterLoad([into]).catch(() => {});
  }
  finally { working.value = false; }
}

// Controller name and colour (Settings).
const padDraft = ref("");
watch(() => [dialog.value, status.info?.pad.name], () => { padDraft.value = status.info?.pad.custom ? status.info.pad.name : ""; });
const colourOptions = computed(() => [{ v: "", label: "Not set" }, ...(status.info?.pad.colours ?? []).map((c) => ({ v: c, label: c }))]);
const saveColour = (c?: string | number) => { const p = status.info?.pad; if (p) nameController(String(c ?? ""), p.custom ? p.name : ""); };
const savePadName = () => { const p = status.info?.pad; if (p && padDraft.value.trim() !== (p.custom ? p.name : "")) nameController(p.colour, padDraft.value); };

// Copy the profile on screen over another onboard profile.
async function copyProfile(to: number) {
  const from = status.activeProfile;
  if (!confirm(`Copy ${profileLabel(from)} over ${profileLabel(to)}?\n\nThis replaces the settings in ${profileLabel(to)}. They're saved to a backup first (see Backups).`)) return;
  working.value = true;
  try {
    await flush();
    const saved = await invoke<string | null>("copy_profile", { from, to, allowGuessed: prefs.allowUnconfirmed });
    toast(saved ? `Copied to ${profileLabel(to)}. Its old settings are in Backups.` : `${profileLabel(to)} was already the same`, "ok", 6000);
  } catch (e) { toast(String(e), "err", 8000); }
  finally { working.value = false; }
}
</script>

<template>
  <div v-if="dialog && dialog !== 'health' && dialog !== 'calibrate'" class="veil" @click.self="dialog = null">
    <div class="dlg" :class="dialog">
      <div class="dh">
        <h2>{{ { hints: "Shortcut hints", backups: "Backups", library: "Config library", settings: "Settings & about", diagnostics: "Diagnostic report" }[dialog] }}</h2>
        <button class="close" @click="dialog = null">×</button>
      </div>

      <div class="db" v-if="dialog === 'hints'">
        <p class="note">Button combos on the controller itself. Point at one to see it on the controller.</p>
        <div class="hintwrap">
          <div class="hlist">
            <section v-for="g in groups" :key="g.name">
              <h3><svg v-if="g.icon" viewBox="0 0 24 24" class="gi"><path :d="ICON[g.icon]" /></svg>{{ g.name }}</h3>
              <div v-for="i in g.items" :key="i.combo" class="hint" :class="{ hov: hovered === i }" tabindex="0"
                @mouseenter="hovered = i" @focus="hovered = i" @mouseleave="hovered = null" @blur="hovered = null">
                <span class="combo" :aria-label="i.combo">
                  <template v-if="i.keys">
                    <span v-if="i.hold" class="hold" :title="'hold' + (i.hold === true ? '' : ' for ' + i.hold)">
                      <svg viewBox="0 0 24 24"><circle cx="12" cy="13" r="8" /><path d="M12 9 V13 L14.5 15 M10 2.5 H14" /></svg>{{ i.hold === true ? "hold" : i.hold }}
                    </span>
                    <template v-for="(k, n) in i.keys" :key="n">
                      <span v-if="n" class="plus">+</span>
                      <template v-for="(alt, m) in k.split('|')" :key="alt"><span v-if="m" class="or">/</span><KeyGlyph :k="alt + (k.includes(':') && !alt.includes(':') ? ':' + k.split(':')[1] : '')" /></template>
                    </template>
                    <span v-if="i.taps" class="taps">×{{ i.taps }}</span>
                    <template v-if="i.then">
                      <span class="then">then</span>
                      <template v-for="(k, n) in i.then" :key="'t' + n">
                        <template v-for="(alt, m) in k.split('|')" :key="alt"><span v-if="m" class="or">/</span><KeyGlyph :k="alt" /></template>
                      </template>
                    </template>
                  </template>
                  <kbd v-else>{{ i.combo }}</kbd>
                </span>
                <span class="does">
                  <span class="dots" v-if="i.dots"><i v-for="c in i.dots" :key="c" :style="{ background: c, boxShadow: '0 0 6px ' + c }" /></span>{{ i.does }}<small v-if="i.note" class="hnote">{{ i.note }}</small>
                </span>
              </div>
            </section>
          </div>
          <aside class="diagram">
            <MiniPad :white="whitePad" :keys="litKeys" />
            <p class="cap" v-if="hovered">{{ hovered.combo }}</p>
            <p class="cap dim" v-else>Point at a shortcut</p>
          </aside>
        </div>
      </div>

      <div class="db" v-else-if="dialog === 'backups'">
        <p class="note">TuxSir Redux backs up each controller the first time it connects, and saves the old settings whenever you load, copy or restore over them.</p>
        <p v-if="!status.connected" class="warn">Connect the controller (XInput mode) to back up or restore.</p>
        <div class="row"><span><b>Back up now</b><small>A full copy of the controller's settings: all profiles, shift layer and lights.</small></span><button :disabled="!status.connected || working" @click="runBackup">Back up now</button></div>
        <div class="row pick">
          <b>Restore a backup</b>
          <p v-if="!files.length" class="note">No backups yet.</p>
          <template v-else>
            <div class="pickline">
              <select v-model="chosen" :disabled="working" aria-label="Backup to restore">
                <option v-for="f in files" :key="f.path" :value="f.path">{{ f.modified }} · {{ backupTitle(f) }}</option>
              </select>
              <button :disabled="!status.connected || working || !picked" @click="picked && restore(picked)">Restore</button>
            </div>
            <small v-if="picked"><b v-if="picked.pad_name" class="from" :class="{ other: status.info && picked.pad !== status.info.pad.id }">{{ picked.pad_name }}</b>Holds {{ contents(picked) }}<template v-if="picked.firmware"> · firmware {{ picked.firmware }}</template> · {{ picked.name }}</small>
          </template>
        </div>
        <pre v-if="report.length" ref="logBox" class="report">{{ report.join("\n") }}</pre>
        <div class="foot"><button class="ghost" @click="invoke('open_folder', { which: 'backups' })">Open backups folder</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'library'">
        <StarterPresets v-model:working="working" />
        <h3 class="sec">Your setups</h3>
        <p class="note">Save setups by name and load them into any profile. Files are plain TOML, easy to share.</p>
        <div class="save">
          <Seg v-model="saveWhat" :options="[{ v: 'profile', label: status.layer === 'shift' ? 'Shift layer' : `Profile ${status.activeProfile}` }, { v: 'lights', label: 'Lights' }]" small />
          <input v-model="saveName" placeholder="Name, e.g. Helldivers" @keyup.enter="librarySave" />
          <button :disabled="!status.connected || !saveName.trim()" @click="librarySave">Save</button>
        </div>
        <div class="copy">
          <span>Copy {{ profileLabel(status.activeProfile) }} to</span>
          <template v-for="n in 4" :key="n"><button v-if="n !== status.activeProfile" :disabled="!status.connected || working" @click="copyProfile(n)">{{ profileLabel(n) }}</button></template>
        </div>
        <p v-if="!files.length" class="note">Nothing saved yet.</p>
        <div v-for="f in files" :key="f.path" class="row">
          <span><b>{{ f.name }}</b><small>{{ f.kind }} · {{ f.modified }}</small></span>
          <span class="tc load">
            <template v-if="f.kind === 'profile'">
              <small>into</small>
              <select :value="targetOf(f)" :disabled="working" title="Where to load it" @change="target[f.path] = ($event.target as HTMLSelectElement).value">
                <option v-for="n in 4" :key="n" :value="String(n)">{{ profileLabel(n) }}</option><option value="shift">Shift layer</option>
              </select>
            </template>
            <button :disabled="!status.connected || working" @click="libraryLoad(f)">{{ f.kind === "lights" ? "Load into lights" : "Load" }}</button>
          </span>
        </div>
        <SharePreset />
        <div class="foot"><button class="ghost" @click="invoke('open_folder', { which: 'library' })">Open library folder</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'diagnostics'">
        <p class="note">This is everything that's in the report. It stays on this computer until you share it yourself.</p>
        <pre class="report diag">{{ diag || "Looking at the controller and the system…" }}</pre>
        <div class="diagacts"><button :disabled="!diag" @click="copyDiagnostics">Copy</button><button :disabled="!diag" @click="saveDiagnostics">Save as a file</button><button class="ghost" @click="openUrl('https://github.com/owens2410/tuxsir-redux/issues/new?template=bug_report.yml')">Report a problem on GitHub</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'settings'">
        <div class="set"><span><b>Start on login</b><small>Starts hidden in the system tray.</small></span><Toggle :model-value="autostart" @update:model-value="setAutostart" /></div>
        <div class="set"><span><b>Profile pop-up</b><small>Show a desktop notification when you switch profile on the controller (M + right stick).</small></span><Toggle :model-value="notifyProfile" @update:model-value="setNotifyProfile" /></div>
        <div class="set"><span><b>App updates</b><small v-if="installing === 'done'" class="new">TuxSir Redux {{ update?.version }} is installed. Restart the app to use it.</small><small v-else-if="installing === 'busy'">{{ percent < 100 ? `Downloading ${update?.version}… ${percent}%` : "Checking and installing…" }}</small><small v-else-if="update" class="new">TuxSir Redux {{ update.version }} is out (you have {{ version }}). <a href="#" @click.prevent="openUrl(update.url)">What's new</a></small><small v-else>Asks GitHub for new versions when the app starts and once a day. Nothing is installed by itself.</small></span>
          <span class="tc"><button v-if="installing === 'done'" @click="restartApp">Restart now</button><button v-else-if="update && canInstall" :disabled="installing === 'busy'" @click="installUpdate">{{ installing === "busy" ? "Installing…" : "Install update" }}</button><button v-else-if="update" @click="openUrl(update.url)">Open download page</button><button v-else :disabled="checking" @click="checkUpdate">{{ checking ? "Checking…" : "Check now" }}</button><Toggle :model-value="updateAuto" @update:model-value="setUpdateAuto" /></span>
        </div>
        <div class="set"><span><b>Tray icon colour</b><small>Match system theme follows your Plasma colours (white on a dark panel).</small></span>
          <span class="tc">
            <select :value="trayChoice" @change="setTrayColour(($event.target as HTMLSelectElement).value)">
              <option value="theme">Match system theme</option><option value="#ffffff">White</option><option value="#000000">Black</option><option value="custom">Custom</option>
            </select>
            <input v-if="trayChoice === 'custom'" type="color" :value="trayColour" @change="setTrayColour(($event.target as HTMLInputElement).value)" />
          </span>
        </div>
        <div class="set"><span><b>Allow unconfirmed settings</b><small>Settings marked <i class="q">?</i> are decoded but not yet checked by a capture. Changing them is probably fine, but not proven.</small></span><Toggle v-model="prefs.allowUnconfirmed" /></div>
        <div v-if="status.info" class="set"><span><b>{{ status.info.pad.name }}</b><small>{{ status.info.connection }} · firmware {{ status.info.firmware }}<template v-if="status.info.dongle_firmware"> · dongle {{ status.info.dongle_firmware }}</template><template v-if="!status.info.tested"> · untested firmware</template></small></span>
          <span class="tc"><Seg class="cseg" :model-value="status.info.pad.colour" :options="colourOptions" small @update:model-value="saveColour" />
            <input v-model="padDraft" class="pn" maxlength="32" :placeholder="status.info.pad.custom ? 'Name' : status.info.pad.name" title="Controller name (empty = made from its colour)" @keydown.enter="savePadName" @blur="savePadName" /></span>
        </div>
        <h3 class="sec">Tools</h3>
        <div class="set"><span><b>Controller health</b><small>Check for stick drift, worn triggers and the right deadzones. Takes about 30 seconds and changes nothing on the controller.</small></span><button :disabled="!status.connected" :title="status.connected ? '' : 'Connect the controller in XInput mode first'" @click="dialog = 'health'">Check now</button></div>
        <div class="set"><span><b>Guided calibration</b><small>Step by step through the controller's own stick, trigger or gyro calibration. Only needed if something is wrong.</small></span><button :disabled="!status.connected" :title="status.connected ? '' : 'Connect the controller in XInput mode first'" @click="dialog = 'calibrate'">Start…</button></div>
        <div class="set"><span><b>Diagnostic report</b><small>Versions, connection and system details for a bug report. Never your controller's serial number or your name.</small></span><button @click="dialog = 'diagnostics'">Make report</button></div>
        <div class="about">
          <img src="/logo.png" alt="" />
          <div>
            <h3>TuxSir Redux <small>{{ version }}</small></h3>
            <p>Configure the GameSir Cyclone 2 on Linux.</p>
            <p class="small">Unofficial. Not affiliated with or endorsed by GameSir. The protocol was worked out only by watching USB traffic. Use at your own risk.</p>
            <p class="small">Tux by Larry Ewing, created with The GIMP.</p>
            <button class="ghost" @click="openUrl('https://github.com/owens2410/tuxsir-redux')">Project on GitHub</button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.veil { position: fixed; inset: 0; background: #0009; display: grid; place-items: center; z-index: 20; }
.dlg { width: min(640px, 92vw); max-height: 86vh; background: #1a1b1f; border: 1px solid #2f323a; border-radius: 14px; display: grid; grid-template-rows: auto minmax(0, 1fr); box-shadow: 0 20px 60px #000a; }
.dlg.hints { width: min(1020px, 95vw); }
.dh { display: flex; justify-content: space-between; align-items: center; padding: 16px 20px 6px; }
.dh h2 { margin: 0; font-size: 19px; }
.close { background: none; border: 0; color: #aaa; font-size: 24px; padding: 0 6px; }
.db { overflow-y: auto; padding: 6px 20px 20px; display: flex; flex-direction: column; gap: 10px; }
.note { margin: 0; font-size: 12.5px; color: #8b8f98; }
.warn { margin: 0; font-size: 13px; color: #e9b949; }
.hintwrap { display: grid; grid-template-columns: minmax(0, 1fr) 280px; gap: 22px; align-items: start; }
.hlist section { margin-bottom: 16px; }
.hlist h3 { display: flex; align-items: center; gap: 8px; margin: 0 0 4px; font-size: 13px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--accent, #e0463f); }
.gi { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
.hint { display: grid; grid-template-columns: 230px 1fr; gap: 12px; padding: 6px 8px; margin: 0 -8px; font-size: 13px; align-items: center; border-radius: 8px; outline: none; }
.hint.hov { background: #23252b; }
.combo { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; }
.plus, .or { color: #6a6e78; font-weight: 700; font-size: 12px; }
.hold { display: inline-flex; align-items: center; gap: 3px; padding: 1px 6px 1px 4px; border-radius: 10px; background: #2c2410; color: #e9b949; font: 600 11px system-ui; margin-right: 2px; }
.hold svg { width: 13px; height: 13px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; }
.taps { padding: 1px 6px; border-radius: 10px; background: #1d2a3f; color: #7fb0ff; font: 700 11px system-ui; }
.then { color: #8b8f98; font-size: 11px; font-style: italic; margin: 0 2px; }
.dots { display: inline-flex; gap: 4px; margin-right: 7px; vertical-align: 1px; }
.dots i { width: 9px; height: 9px; border-radius: 50%; display: inline-block; }
.hnote { display: inline-block; margin-left: 6px; color: #8b8f98; font-size: 11.5px; }
.diagram { position: sticky; top: 0; background: #141519; border: 1px solid #2a2d33; border-radius: 12px; padding: 14px 12px 10px; }
.cap { margin: 8px 0 0; text-align: center; font-size: 12.5px; color: #e6e7ea; font-weight: 600; min-height: 1.4em; }
.cap.dim { color: #6a6e78; font-weight: 400; }
kbd { background: #26282e; border: 1px solid #3a3d44; border-bottom-width: 2px; border-radius: 6px; padding: 2px 6px; font: 600 12px system-ui; color: #fff; justify-self: start; }
.row, .set { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 12px; background: #202227; border: 1px solid #2c2f37; border-radius: 10px; }
.row span, .set span { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.row small, .set small { color: #8b8f98; font-size: 12px; }
.save { display: grid; grid-template-columns: 220px 1fr auto; gap: 8px; align-items: center; }
.save input { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 7px 10px; font: inherit; }
.copy { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; font-size: 13px; color: #c9ccd3; }
.copy button { padding: 5px 12px; font-size: 13px; }
.row small .from { margin-right: 6px; color: #c9ccd3; }
.row small .from.other { color: #e9b949; }
.set small.new { color: #3ecf6e; }
.set small a { color: inherit; }
.row.pick { flex-direction: column; align-items: stretch; gap: 8px; }
.pickline { display: flex; gap: 8px; }
.pickline select { flex: 1; min-width: 0; background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 7px 10px; font: inherit; }
.pick small { word-break: break-word; }
.report { flex-shrink: 0; margin: 0; max-height: 260px; overflow: auto; padding: 10px 12px; background: #0c0d0f; border: 1px solid #2a2d33; border-radius: 8px; color: #b8f2c8; font: 12px/1.45 ui-monospace, "JetBrains Mono", monospace; white-space: pre-wrap; }
.report.diag { max-height: 52vh; color: #c9ccd3; }
.diagacts { display: flex; flex-wrap: wrap; gap: 8px; }
.dlg.diagnostics { width: min(820px, 94vw); }
.foot { display: flex; justify-content: flex-end; }
.set .tc { flex-direction: row; align-items: center; gap: 8px; flex-shrink: 0; }
.row .tc.load { flex-direction: row; align-items: center; gap: 8px; flex-shrink: 0; }
.tc.load select { max-width: 190px; }
.tc select { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 6px 8px; font: inherit; }
.tc .cseg { width: 190px; }
.tc .pn { width: 150px; background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 6px 8px; font: inherit; }
.tc input[type="color"] { width: 34px; height: 30px; padding: 0; border: 1px solid #353841; border-radius: 6px; background: none; cursor: pointer; }
.ghost { background: transparent; }
.q { display: inline-grid; place-items: center; width: 14px; height: 14px; border-radius: 50%; background: #3a3d44; color: #e9b949; font: 700 9px system-ui; font-style: normal; }
.sec { margin: 6px 0 0; font-size: 12.5px; text-transform: uppercase; letter-spacing: 0.06em; color: #8b8f98; }
.set > button { flex-shrink: 0; }
.about { display: flex; gap: 16px; align-items: flex-start; margin-top: 6px; padding-top: 14px; border-top: 1px solid #2c2f37; }
.about img { width: 96px; }
.about h3 { margin: 0 0 4px; }
.about h3 small { color: #8b8f98; font-weight: 400; }
.about p { margin: 0 0 6px; font-size: 13px; }
.about .small { font-size: 12px; color: #8b8f98; }
</style>
