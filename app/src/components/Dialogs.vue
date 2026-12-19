<script setup lang="ts">
// Footer dialogs: shortcut hints, restore a backup, config library, settings/about.
import { ref, watch, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import shortcuts from "../../../data/shortcuts.json";
import { status, prefs, toast, connect, reloadProfile, flush } from "../store";
import Toggle from "./Toggle.vue";
import Seg from "./Seg.vue";

export type Dialog = "hints" | "restore" | "library" | "settings" | "backup" | null;
const dialog = defineModel<Dialog>({ required: true });

interface FileEntry { name: string; path: string; kind: string; modified: string }
const files = ref<FileEntry[]>([]);
const autostart = ref(false);
const trayColour = ref("theme");
const notifyProfile = ref(true);
const trayChoice = computed(() => (["theme", "#ffffff", "#000000"].includes(trayColour.value) ? trayColour.value : "custom"));
const version = ref("");
const saveName = ref("");
const saveWhat = ref<"profile" | "lights">("profile");
const working = ref(false);
const report = ref<string[]>([]);

const STATUS: Record<string, string> = { confirmed: "tried on the pad", app: "shown in GameSir Connect", manual: "from the manual, not tried yet" };
const profileRec = computed(() => (status.layer === "shift" ? "shift" : String(status.activeProfile)));

watch(dialog, async (d) => {
  files.value = [];
  if (d !== "backup") report.value = [];
  if (d === "backup") runBackup();
  if (d === "restore") files.value = await invoke<FileEntry[]>("list_backups");
  if (d === "library") files.value = await invoke<FileEntry[]>("list_library");
  if (d === "settings") {
    autostart.value = await invoke<boolean>("autostart_get");
    trayColour.value = await invoke<string>("tray_colour_get");
    notifyProfile.value = await invoke<boolean>("notify_profile_get");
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

async function setTrayColour(c: string) {
  if (c === "custom") c = trayChoice.value === "custom" ? trayColour.value : "#3ecf6e";
  try { await invoke("tray_colour_set", { colour: c }); trayColour.value = c; }
  catch (e) { toast(`Couldn't change the tray icon colour: ${e}`, "err"); }
}

async function restore(f: FileEntry) {
  if (!confirm(`Restore ${f.name}?\n\nThis writes the whole backup (all 4 profiles, shift layer and lights) back to the controller.`)) return;
  working.value = true;
  report.value = [];
  try {
    await flush();
    report.value = await invoke<string[]>("restore", { path: f.path });
    toast("Restore finished and checked", "ok");
    await invoke("disconnect");
    status.connected = false;
    await connect();
  } catch (e) {
    report.value = String(e).split("\n");
    toast("Restore stopped: see the report", "err", 8000);
  } finally { working.value = false; }
}

async function runBackup() {
  working.value = true;
  report.value = ["Backing up…"];
  try {
    await flush();
    report.value = await invoke<string[]>("backup");
    toast("Backup saved", "ok");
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

async function libraryLoad(f: FileEntry) {
  const into = f.kind === "lights" ? "lights" : profileRec.value;
  const where = f.kind === "lights" ? "the lights" : status.layer === "shift" ? "the shift layer" : `profile ${status.activeProfile}`;
  if (!confirm(`Load "${f.name}" into ${where}? This replaces its current settings on the controller.`)) return;
  working.value = true;
  try {
    await flush();
    await invoke("library_load", { path: f.path, rec: into, allowGuessed: prefs.allowUnconfirmed });
    await invoke("disconnect");
    status.connected = false;
    await connect();
    if (status.layer === "shift") await reloadProfile();
    toast(`Loaded "${f.name}" into ${where}`, "ok");
  } catch (e) { toast(String(e), "err", 8000); }
  finally { working.value = false; }
}
</script>

<template>
  <div v-if="dialog" class="veil" @click.self="dialog = null">
    <div class="dlg" :class="dialog">
      <div class="dh">
        <h2>{{ { hints: "Shortcut hints", restore: "Restore a backup", library: "Config library", settings: "Settings & about", backup: "Backup" }[dialog] }}</h2>
        <button class="close" @click="dialog = null">×</button>
      </div>

      <div class="db" v-if="dialog === 'hints'">
        <p class="note">Button combos on the controller itself. Marked ones haven't been tried on a pad yet.</p>
        <div class="groups">
          <section v-for="g in shortcuts.groups" :key="g.name">
            <h3>{{ g.name }}</h3>
            <div v-for="i in g.items" :key="i.combo" class="hint">
              <kbd>{{ i.combo }}</kbd><span>{{ i.does }}<i v-if="i.status !== 'confirmed'" class="st" :title="STATUS[i.status]">{{ i.status === 'app' ? 'app' : '?' }}</i></span>
            </div>
          </section>
        </div>
      </div>

      <div class="db" v-else-if="dialog === 'backup'">
        <p class="note">A full copy of the controller's settings (all profiles, shift layer and lights). Restore it any time from <b>Restore</b>.</p>
        <pre class="report">{{ report.join("\n") }}</pre>
        <div class="foot"><button class="ghost" @click="invoke('open_folder', { which: 'backups' })">Open backups folder</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'restore'">
        <p class="note">Backups are full copies of the controller's settings. TuxSir Redux made one automatically the first time it connected.</p>
        <p v-if="!status.connected" class="warn">Connect the controller (XInput mode) to restore.</p>
        <p v-if="!files.length" class="note">No backups yet. Use <b>Backup</b> in the footer to make one.</p>
        <div v-for="f in files" :key="f.path" class="row">
          <span><b>{{ f.name }}</b><small>{{ f.modified }}</small></span>
          <button :disabled="!status.connected || working" @click="restore(f)">Restore</button>
        </div>
        <pre v-if="report.length" class="report">{{ report.join("\n") }}</pre>
        <div class="foot"><button class="ghost" @click="invoke('open_folder', { which: 'backups' })">Open backups folder</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'library'">
        <p class="note">Save setups by name and load them into any profile. Files are plain TOML, easy to share.</p>
        <div class="save">
          <Seg v-model="saveWhat" :options="[{ v: 'profile', label: status.layer === 'shift' ? 'Shift layer' : `Profile ${status.activeProfile}` }, { v: 'lights', label: 'Lights' }]" small />
          <input v-model="saveName" placeholder="Name, e.g. Helldivers" @keyup.enter="librarySave" />
          <button :disabled="!status.connected || !saveName.trim()" @click="librarySave">Save</button>
        </div>
        <p v-if="!files.length" class="note">Nothing saved yet.</p>
        <div v-for="f in files" :key="f.path" class="row">
          <span><b>{{ f.name }}</b><small>{{ f.kind }} · {{ f.modified }}</small></span>
          <button :disabled="!status.connected || working" @click="libraryLoad(f)">Load into {{ f.kind === 'lights' ? 'lights' : status.layer === 'shift' ? 'shift layer' : `profile ${status.activeProfile}` }}</button>
        </div>
        <div class="foot"><button class="ghost" @click="invoke('open_folder', { which: 'library' })">Open library folder</button></div>
      </div>

      <div class="db" v-else-if="dialog === 'settings'">
        <div class="set"><span><b>Start on login</b><small>Starts hidden in the system tray.</small></span><Toggle :model-value="autostart" @update:model-value="setAutostart" /></div>
        <div class="set"><span><b>Profile pop-up</b><small>Show a desktop notification when you switch profile on the controller (M + right stick).</small></span><Toggle :model-value="notifyProfile" @update:model-value="setNotifyProfile" /></div>
        <div class="set"><span><b>Tray icon colour</b><small>Match system theme follows your Plasma colours (white on a dark panel).</small></span>
          <span class="tc">
            <select :value="trayChoice" @change="setTrayColour(($event.target as HTMLSelectElement).value)">
              <option value="theme">Match system theme</option><option value="#ffffff">White</option><option value="#000000">Black</option><option value="custom">Custom</option>
            </select>
            <input v-if="trayChoice === 'custom'" type="color" :value="trayColour" @change="setTrayColour(($event.target as HTMLInputElement).value)" />
          </span>
        </div>
        <div class="set"><span><b>Allow unconfirmed settings</b><small>Settings marked <i class="q">?</i> are decoded but not yet checked by a capture. Changing them is probably fine, but not proven.</small></span><Toggle v-model="prefs.allowUnconfirmed" /></div>
        <div v-if="status.info" class="set"><span><b>Controller</b><small>{{ status.info.connection }} · firmware {{ status.info.firmware }}<template v-if="status.info.dongle_firmware"> · dongle {{ status.info.dongle_firmware }}</template><template v-if="!status.info.tested"> · untested firmware</template></small></span></div>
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
.dlg.hints { width: min(900px, 94vw); }
.dh { display: flex; justify-content: space-between; align-items: center; padding: 16px 20px 6px; }
.dh h2 { margin: 0; font-size: 19px; }
.close { background: none; border: 0; color: #aaa; font-size: 24px; padding: 0 6px; }
.db { overflow-y: auto; padding: 6px 20px 20px; display: flex; flex-direction: column; gap: 10px; }
.note { margin: 0; font-size: 12.5px; color: #8b8f98; }
.warn { margin: 0; font-size: 13px; color: #e9b949; }
.groups { columns: 2 320px; column-gap: 24px; }
.groups section { break-inside: avoid; margin-bottom: 14px; }
.groups h3 { margin: 0 0 6px; font-size: 13px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--accent, #e0463f); }
.hint { display: grid; grid-template-columns: 150px 1fr; gap: 10px; padding: 4px 0; font-size: 13px; align-items: baseline; }
kbd { background: #26282e; border: 1px solid #3a3d44; border-bottom-width: 2px; border-radius: 6px; padding: 2px 6px; font: 600 12px system-ui; color: #fff; justify-self: start; }
.st { font-style: normal; font-size: 10px; margin-left: 6px; padding: 0 5px; border-radius: 6px; background: #3a3d44; color: #e9b949; cursor: help; }
.row, .set { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 12px; background: #202227; border: 1px solid #2c2f37; border-radius: 10px; }
.row span, .set span { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.row small, .set small { color: #8b8f98; font-size: 12px; }
.save { display: grid; grid-template-columns: 220px 1fr auto; gap: 8px; align-items: center; }
.save input { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 7px 10px; font: inherit; }
.report { margin: 0; max-height: 260px; overflow: auto; padding: 10px 12px; background: #0c0d0f; border: 1px solid #2a2d33; border-radius: 8px; color: #b8f2c8; font: 12px/1.45 ui-monospace, "JetBrains Mono", monospace; white-space: pre-wrap; }
.foot { display: flex; justify-content: flex-end; }
.set .tc { flex-direction: row; align-items: center; gap: 8px; flex-shrink: 0; }
.tc select { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 8px; padding: 6px 8px; font: inherit; }
.tc input[type="color"] { width: 34px; height: 30px; padding: 0; border: 1px solid #353841; border-radius: 6px; background: none; cursor: pointer; }
.ghost { background: transparent; }
.q { display: inline-grid; place-items: center; width: 14px; height: 14px; border-radius: 50%; background: #3a3d44; color: #e9b949; font: 700 9px system-ui; font-style: normal; }
.about { display: flex; gap: 16px; align-items: flex-start; margin-top: 6px; padding-top: 14px; border-top: 1px solid #2c2f37; }
.about img { width: 96px; }
.about h3 { margin: 0 0 4px; }
.about h3 small { color: #8b8f98; font-weight: 400; }
.about p { margin: 0 0 6px; font-size: 13px; }
.about .small { font-size: 12px; color: #8b8f98; }
</style>
