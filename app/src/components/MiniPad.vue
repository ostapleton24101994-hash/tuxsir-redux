<script setup lang="ts">
// Small, non-interactive controller for the shortcut hints: same layout as
// Controller.vue, but every button is its own shape so a combo can light up
// exactly the buttons it uses. `keys` are ids from data/shortcuts.json.
import { computed } from "vue";

const props = defineProps<{ keys: string[]; white?: boolean }>();
const ANY = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT"];
const lit = computed(() => {
  const m = new Map<string, string>();
  for (const raw of props.keys) {
    const [k, dir = ""] = raw.split(":");
    for (const alt of k.split("|")) (alt === "any" ? ANY : [alt]).forEach((a) => m.set(a, dir));
  }
  return m;
});
const on = (k: string) => lit.value.has(k);
// A stick lights for both a click (LS) and a move (Lstick).
const stick = (s: "L" | "R") => on(s + "S") || on(s + "stick");
const dirOf = (k: string) => lit.value.get(k) ?? "";
const HX = 512, HY = 295;
const faces = [
  { x: 757, y: 318, l: "Y" }, { x: 693, y: 384, l: "X" }, { x: 821, y: 384, l: "B" }, { x: 757, y: 450, l: "A" },
];
const sticks = [{ s: "L" as const, x: 265, y: 380 }, { s: "R" as const, x: 638, y: 530 }];
</script>

<template>
  <svg class="mini" :class="{ white }" viewBox="60 130 905 780" xmlns="http://www.w3.org/2000/svg">
    <!-- triggers and bumpers -->
    <path class="trig" :class="{ on: on('LT') }" d="M232 214 C250 178 300 166 350 170 C362 172 366 182 362 196 C318 196 274 204 244 226 Z" />
    <path class="trig" :class="{ on: on('RT') }" d="M792 214 C774 178 724 166 674 170 C662 172 658 182 662 196 C706 196 750 204 780 226 Z" />
    <text x="300" y="160" class="tag" :class="{ lt: on('LT') }">LT</text><text x="724" y="160" class="tag" :class="{ lt: on('RT') }">RT</text>
    <path class="shell" d="M200 268 C215 240 300 225 380 218 C460 214 564 214 644 218 C724 225 809 240 824 268
      C870 300 900 380 935 520 C965 640 975 760 930 815 C900 845 845 830 815 780 C780 720 740 670 690 662
      L334 662 C284 670 244 720 209 780 C179 830 124 845 94 815 C49 760 59 640 89 520 C124 380 154 300 200 268 Z" />
    <path class="bump" :class="{ on: on('LB') }" d="M192 262 C204 228 262 208 352 202 L376 214 C292 220 230 240 210 272 Z" />
    <path class="bump" :class="{ on: on('RB') }" d="M832 262 C820 228 762 208 672 202 L648 214 C732 220 794 240 814 272 Z" />

    <!-- sticks, with arrows when moved -->
    <g v-for="t in sticks" :key="t.s" :class="{ on: stick(t.s) }">
      <circle :cx="t.x" :cy="t.y" r="64" class="btn cap" />
      <circle :cx="t.x" :cy="t.y" r="38" class="ring top" />
      <g v-if="on(t.s + 'stick')" class="arrows" :transform="`translate(${t.x} ${t.y})`">
        <template v-if="dirOf(t.s + 'stick') !== 'lr'"><path d="M-22 -86 L0 -110 L22 -86" /><path d="M-22 86 L0 110 L22 86" /></template>
        <template v-if="dirOf(t.s + 'stick') !== 'ud'"><path d="M-86 -22 L-110 0 L-86 22" /><path d="M86 -22 L110 0 L86 22" /></template>
      </g>
      <circle v-if="on(t.s + 'S')" :cx="t.x" :cy="t.y" r="14" class="press" />
    </g>

    <!-- D-pad -->
    <g :class="{ on: on('Dpad') }">
      <path class="btn dpad" d="M360 478 Q360 468 370 468 H400 Q410 468 410 478 V520 H452 Q462 520 462 530 V560 Q462 570 452 570 H410 V612 Q410 622 400 622 H370 Q360 622 360 612 V570 H318 Q308 570 308 560 V530 Q308 520 318 520 H360 Z" />
      <g v-if="on('Dpad')" class="tri">
        <template v-if="dirOf('Dpad') !== 'lr'"><path d="M385 482 L402 506 H368 Z" /><path d="M385 608 L402 584 H368 Z" /></template>
        <template v-if="dirOf('Dpad') !== 'ud'"><path d="M322 545 L346 528 V562 Z" /><path d="M448 545 L424 528 V562 Z" /></template>
      </g>
    </g>

    <!-- face buttons -->
    <g v-for="f in faces" :key="f.l" :class="{ on: on(f.l) }">
      <circle :cx="f.x" :cy="f.y" r="31" class="btn" /><text :x="f.x" :y="f.y + 12" class="face">{{ f.l }}</text>
    </g>

    <!-- centre buttons -->
    <rect :class="{ on: on('View') }" x="-13" y="-24" width="26" height="48" rx="13" class="btn" transform="translate(386 306) rotate(-40)" />
    <rect :class="{ on: on('Menu') }" x="-13" y="-24" width="26" height="48" rx="13" class="btn" transform="translate(638 306) rotate(40)" />
    <rect :class="{ on: on('Share') }" x="484" y="359" width="56" height="26" rx="13" class="btn" />
    <g :class="{ on: on('M') }"><rect x="484" y="594" width="56" height="26" rx="13" class="btn" /><text x="512" y="614" class="tag sm">M</text></g>
    <g :class="{ on: on('Home') }">
      <circle :cx="HX" :cy="HY" r="34" class="btn" />
      <path class="glyph" d="M494 300 L512 283 L530 300 M499 297 V312 H525 V297" />
    </g>

    <!-- back paddles, shown below the pad -->
    <g :class="{ on: on('L4') }"><path class="pad4" d="M412 712 Q412 700 424 700 H476 Q488 700 488 712 V770 L462 812 Q458 818 450 818 Q442 818 438 812 L412 770 Z" /><text x="450" y="760" class="tag dk">L4</text></g>
    <g :class="{ on: on('R4') }"><path class="pad4" d="M536 712 Q536 700 548 700 H600 Q612 700 612 712 V770 L586 812 Q582 818 574 818 Q566 818 562 812 L536 770 Z" /><text x="574" y="760" class="tag dk">R4</text></g>
    <text x="512" y="880" class="tag back">back</text>
  </svg>
</template>

<style scoped>
.mini { --part: #24262c; --line: #6a6e78; --shell: #17181c; --edge: #34373f; --btn: #1b1c20; --pd: #4a4d55; --ink: #8b8f98; --pdink: #c9ccd3; width: 100%; height: auto; display: block; }
.mini.white { --part: #dcdee3; --line: #8a8e98; --shell: #e4e6ea; --edge: #ffffff; --btn: #fafbfc; --pd: #d3d6db; --ink: #5b5f69; --pdink: #2b2d33; }
/* Accents as in Controller.vue; a lit button still wins. */
.bump:not(.on), g:not(.on) > .dpad { fill: #474b53; stroke: #8b8f98; }
.white .trig:not(.on) { fill: #e9ebee59; }
.white .bump:not(.on), .white g:not(.on) > .dpad { fill: #a58a5c; stroke: #6f5a35; }
.white g:not(.on) > .cap { fill: #868a92; stroke: #f0562f; }
.white g:not(.on) > .top { stroke: #c3c6cc; }
path, circle, rect { fill: var(--part); stroke: var(--line); stroke-width: 4; transition: fill 0.15s, stroke 0.15s; }
.shell { fill: var(--shell); stroke: var(--edge); stroke-width: 3; }
.btn { fill: var(--btn); }
.ring { fill: none; stroke-width: 3; }
.glyph { fill: none; stroke-width: 3; }
.pad4 { fill: var(--pd); stroke: var(--line); }
text { font: 700 24px system-ui, sans-serif; text-anchor: middle; fill: var(--ink); stroke: none; }
.face { font-size: 32px; }
.tag.sm { font-size: 20px; }
.tag.dk { font-size: 20px; fill: var(--pdink); }
.tag.back { font-size: 18px; fill: #6a6e78; }
.on path, .on circle, .on rect, path.on, rect.on { stroke: var(--accent, #e0463f); }
.on .btn, .on.btn, path.on, .on .pad4 { fill: color-mix(in srgb, var(--accent, #e0463f) 35%, var(--btn)); }
.on .ring, .on .glyph { stroke: #fff; }
.on text, text.lt { fill: #fff; }
.white .on .ring, .white .on .glyph { stroke: #2b2d33; }
.white .on text { fill: #2b2d33; }
.arrows path { fill: none; stroke: var(--accent, #e0463f); stroke-width: 9; stroke-linecap: round; stroke-linejoin: round; }
.tri path { fill: #fff; stroke: none; }
.press { fill: var(--accent, #e0463f); stroke: #fff; stroke-width: 3; }
</style>
