<script setup lang="ts">
// Pick a button / key / mouse action (same names as `tuxsir keys`), with
// visual tabs like GameSir Connect: Controller, Keyboard, Numpad & media, Mouse.
import { ref, computed } from "vue";
import { BUTTON_LABELS } from "../types";
const props = defineProps<{ allowNone?: boolean; label?: string }>();
const model = defineModel<string>();
const show = ref(false);

type K = [name: string, width?: number];
const LABEL: Record<string, string> = {
  key_esc: "Esc", key_grave: "`", key_minus: "-", key_equal: "=", key_backspace: "Backspace", key_tab: "Tab",
  key_lbracket: "[", key_rbracket: "]", key_backslash: "\\", key_capslock: "Caps", key_semicolon: ";", key_apostrophe: "'",
  key_enter: "Enter", key_lshift: "Shift", key_rshift: "Shift", key_comma: ",", key_dot: ".", key_slash: "/",
  key_lctrl: "Ctrl", key_rctrl: "Ctrl", key_super: "Super", key_lalt: "Alt", key_ralt: "Alt", key_space: "Space",
  key_insert: "Ins", key_home: "Home", key_pageup: "PgUp", key_delete: "Del", key_end: "End", key_pagedown: "PgDn",
  key_up: "↑", key_down: "↓", key_left: "←", key_right: "→", key_numlock: "Num",
  kp_slash: "/", kp_asterisk: "*", kp_minus: "-", kp_plus: "+", kp_dot: ".", kp_enter: "Enter",
  media_playpause: "Play / pause", media_stop: "Stop", media_next: "Next", media_prev: "Previous",
  volume_up: "Volume +", volume_down: "Volume −", volume_mute: "Mute",
  mouse_left: "Left click", mouse_middle: "Middle click", mouse_right: "Right click", mouse_4: "Button 4", mouse_5: "Button 5",
  scroll_up: "Scroll up", scroll_down: "Scroll down", none: "None", unset: "(unset)",
  lt: "LT", rt: "RT", l4: "L4", r4: "R4", mic: "Mic", shift: "Shift layer",
};
const short = (n: string) => LABEL[n] ?? BUTTON_LABELS[n] ?? n.replace(/^key_|^kp_/, "").toUpperCase();
const fn = (n: string) => n.startsWith("kp_") ? `Num ${short(n)}` : n === "key_lshift" || n === "key_lctrl" || n === "key_lalt" ? `Left ${short(n)}` : n.startsWith("key_r") && ["key_rshift", "key_rctrl", "key_ralt"].includes(n) ? `Right ${short(n)}` : short(n);
const current = computed(() => (model.value ? fn(model.value) : "Pick…"));

const k = (s: string) => s.split(" ").map((x) => `key_${x}`);
const KEYBOARD: K[][] = [
  [["key_esc", 1.4], ...k("f1 f2 f3 f4 f5 f6 f7 f8 f9 f10 f11 f12").map((n): K => [n])],
  [...k("grave 1 2 3 4 5 6 7 8 9 0 minus equal").map((n): K => [n]), ["key_backspace", 2]],
  [["key_tab", 1.5], ...k("q w e r t y u i o p lbracket rbracket").map((n): K => [n]), ["key_backslash", 1.5]],
  [["key_capslock", 1.75], ...k("a s d f g h j k l semicolon apostrophe").map((n): K => [n]), ["key_enter", 2.25]],
  [["key_lshift", 2.25], ...k("z x c v b n m comma dot slash").map((n): K => [n]), ["key_rshift", 2.75]],
  [["key_lctrl", 1.5], ["key_super", 1.25], ["key_lalt", 1.25], ["key_space", 6.25], ["key_ralt", 1.25], ["key_rctrl", 1.5]],
];
const NAV: (string | null)[][] = [["key_insert", "key_home", "key_pageup"], ["key_delete", "key_end", "key_pagedown"], [null, null, null], [null, "key_up", null], ["key_left", "key_down", "key_right"]];
const NUMPAD: K[][] = [
  [["key_numlock"], ["kp_slash"], ["kp_asterisk"], ["kp_minus"]],
  [["kp_7"], ["kp_8"], ["kp_9"], ["kp_plus"]],
  [["kp_4"], ["kp_5"], ["kp_6"], ["kp_dot"]],
  [["kp_1"], ["kp_2"], ["kp_3"], ["kp_enter"]],
  [["kp_0", 4]],
];
const MEDIA = ["media_prev", "media_playpause", "media_stop", "media_next", "volume_down", "volume_mute", "volume_up"];
const PAD = ["a", "b", "x", "y", "lb", "rb", "lt", "rt", "l3", "r3", "up", "down", "left", "right", "view", "menu", "home", "share", "l4", "r4", "mic", "shift"];
const MOUSE = ["mouse_left", "mouse_middle", "mouse_right", "mouse_4", "mouse_5", "scroll_up", "scroll_down"];

const tabs = ["Controller", "Keyboard", "Numpad & media", "Mouse"] as const;
const groupOf = (n?: string) => !n || PAD.includes(n) ? 0 : n.startsWith("mouse_") || n.startsWith("scroll_") ? 3 : n.startsWith("kp_") || n.startsWith("media_") || n.startsWith("volume_") || NAV.flat().includes(n) || n === "key_numlock" ? 2 : 1;
const tab = ref(0);
function openPicker() { tab.value = groupOf(model.value); show.value = true; }
function pick(n: string) { model.value = n; show.value = false; }
void props;
</script>

<template>
  <button v-if="label" class="add" type="button" @click="openPicker">{{ label }}</button>
  <button v-else class="kp" type="button" @click="openPicker" title="Change"><kbd>{{ current }}</kbd><small>Change</small></button>
  <Teleport to="body">
    <div v-if="show" class="veil" @click.self="show = false">
      <div class="pick">
        <div class="tabs">
          <button v-for="(t, i) in tabs" :key="t" type="button" :class="{ on: tab === i }" @click="tab = i">{{ t }}</button>
          <span class="sp"></span>
          <button v-if="allowNone" type="button" :class="{ on: model === 'none' }" @click="pick('none')">None</button>
          <button type="button" class="x" @click="show = false">×</button>
        </div>

        <div v-if="tab === 0" class="grid pad">
          <button v-for="n in PAD" :key="n" type="button" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
        </div>

        <div v-else-if="tab === 1" class="kbd">
          <div v-for="(row, i) in KEYBOARD" :key="i" class="row">
            <button v-for="[n, w] in row" :key="n" type="button" :style="{ flex: w ?? 1 }" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
          </div>
        </div>

        <div v-else-if="tab === 2" class="np">
          <div class="nav">
            <div v-for="(row, i) in NAV" :key="i" class="row">
              <template v-for="(n, j) in row" :key="j">
                <button v-if="n" type="button" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
                <span v-else class="gap"></span>
              </template>
            </div>
          </div>
          <div class="nums">
            <div v-for="(row, i) in NUMPAD" :key="i" class="row">
              <button v-for="[n, w] in row" :key="n" type="button" :style="{ flex: w ?? 1 }" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
            </div>
          </div>
          <div class="media">
            <button v-for="n in MEDIA" :key="n" type="button" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
          </div>
        </div>

        <div v-else class="grid mouse">
          <button v-for="n in MOUSE" :key="n" type="button" :class="{ on: model === n }" @click="pick(n)">{{ short(n) }}</button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.kp { width: 100%; display: flex; justify-content: space-between; align-items: center; gap: 8px; background: transparent; border: 1px dashed #3a3d44; padding: 5px 8px; }
.kp kbd { background: #2b2e35; border: 1px solid #454952; border-bottom-width: 3px; border-radius: 6px; padding: 3px 9px; font: 600 13px system-ui; color: #fff; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.kp small { color: #8b8f98; font-size: 12px; }
.kp:hover small { color: #e6e7ea; }
.add { background: transparent; justify-self: start; }
.veil { position: fixed; inset: 0; background: #0008; display: grid; place-items: center; z-index: 40; }
.pick { --accent: #e0463f; width: min(860px, 94vw); background: #1a1b1f; border: 1px solid #2f323a; border-radius: 14px; padding: 14px; display: flex; flex-direction: column; gap: 14px; box-shadow: 0 20px 60px #000a; color: #e6e7ea; font: 14px system-ui, "Noto Sans", sans-serif; }
.pick button { background: #24262c; color: #e6e7ea; border: 1px solid #353841; border-radius: 7px; padding: 8px 6px; font: inherit; font-size: 12.5px; cursor: pointer; min-width: 0; }
.pick button:hover { border-color: var(--accent); }
.pick button.on { background: var(--accent); border-color: var(--accent); color: #fff; }
.tabs { display: flex; gap: 6px; align-items: center; }
.tabs button { padding: 7px 14px; }
.tabs .sp { flex: 1; }
.tabs .x { background: none; border: 0; font-size: 22px; padding: 0 6px; color: #aaa; }
.grid { display: grid; gap: 8px; }
.grid.pad { grid-template-columns: repeat(6, 1fr); }
.grid.mouse { grid-template-columns: repeat(4, 1fr); }
.grid button { padding: 12px 6px; }
.kbd, .nav, .nums { display: flex; flex-direction: column; gap: 5px; }
.row { display: flex; gap: 5px; }
.kbd .row button { flex: 1; height: 38px; padding: 0 2px; }
.np { display: grid; grid-template-columns: 1fr 1fr; gap: 20px 28px; }
.nav .row button, .nav .gap { flex: 1; height: 38px; }
.nums .row button { flex: 1; height: 38px; }
.media { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(7, 1fr); gap: 6px; }
</style>
