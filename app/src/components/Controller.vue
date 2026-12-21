<script setup lang="ts">
// Original vector drawing, following Owen's reference design: generic Xbox
// silhouette, GameSir-style layout, line-art. Clickable by zone.
// LEDs (as GameSir numbers them): 1 = left grip band, 2 = ring around Home,
// 3 = right grip band, 4 = small dot under Home (also the battery indicator).
import type { Zone } from "../types";

const props = defineProps<{
  highlight?: Zone | null;
  /** Draw it as the white version. */
  white?: boolean;
  leds?: [string, string, string, string];
}>();
const emit = defineEmits<{ pick: [zone: Zone]; hover: [zone: Zone | null] }>();
const on = (z: Zone) => props.highlight === z;
const zoneEvents = (z: Zone) => ({
  click: () => emit("pick", z),
  mouseenter: () => emit("hover", z),
  mouseleave: () => emit("hover", null),
});
const off = "#3a3d44";
const led = (i: number) => props.leds?.[i] ?? off;
const HX = 512, HY = 295;
const faces = [
  { x: 757, y: 318, l: "Y" }, { x: 693, y: 384, l: "X" }, { x: 821, y: 384, l: "B" }, { x: 757, y: 450, l: "A" },
];
</script>

<template>
  <svg class="pad" :class="{ white }" viewBox="40 150 945 860" xmlns="http://www.w3.org/2000/svg">
    <defs>
      <linearGradient id="shell" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" class="s1" /><stop offset="1" class="s2" />
      </linearGradient>
      <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9" /></filter>
      <filter id="float" x="-50%" y="-50%" width="200%" height="200%"><feDropShadow dx="0" dy="10" stdDeviation="8" flood-color="#000" flood-opacity="0.55" /></filter>
      <pattern id="hatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
        <line x1="0" y1="0" x2="0" y2="8" stroke="#5a5e68" stroke-width="2" />
      </pattern>
      <clipPath id="shellClip">
        <path d="M200 268 C215 240 300 225 380 218 C460 214 564 214 644 218 C724 225 809 240 824 268
          C870 300 900 380 935 520 C965 640 975 760 930 815 C900 845 845 830 815 780 C780 720 740 670 690 662
          L334 662 C284 670 244 720 209 780 C179 830 124 845 94 815 C49 760 59 640 89 520 C124 380 154 300 200 268 Z" />
      </clipPath>
    </defs>

    <!-- TRIGGERS (behind the bumpers) -->
    <g class="zone" :class="{ on: on('triggers') }" v-on="zoneEvents('triggers')">
      <path class="trig" d="M232 214 C250 178 300 166 350 170 C362 172 366 182 362 196 C318 196 274 204 244 226 Z" />
      <path class="trig" d="M792 214 C774 178 724 166 674 170 C662 172 658 182 662 196 C706 196 750 204 780 226 Z" />
      <text x="300" y="196" class="tag">LT</text><text x="724" y="196" class="tag">RT</text>
    </g>

    <!-- SHELL -->
    <path class="shell" d="M200 268 C215 240 300 225 380 218 C460 214 564 214 644 218 C724 225 809 240 824 268
      C870 300 900 380 935 520 C965 640 975 760 930 815 C900 845 845 830 815 780 C780 720 740 670 690 662
      L334 662 C284 670 244 720 209 780 C179 830 124 845 94 815 C49 760 59 640 89 520 C124 380 154 300 200 268 Z" />

    <!-- LIGHTS zone, part 1: grip bands (LED 1 left, LED 3 right), inside the shell -->
    <g class="lights" :class="{ on: on('lights') }" v-on="zoneEvents('lights')" clip-path="url(#shellClip)">
      <g filter="url(#glow)" opacity="0.9">
        <path class="band" d="M138 430 C118 515 122 585 162 622 C200 652 258 660 312 654" :stroke="led(0)" />
        <path class="band" d="M886 430 C906 515 902 585 862 622 C824 652 766 660 712 654" :stroke="led(2)" />
      </g>
      <path class="band core" d="M138 430 C118 515 122 585 162 622 C200 652 258 660 312 654" :stroke="led(0)" />
      <path class="band core" d="M886 430 C906 515 902 585 862 622 C824 652 766 660 712 654" :stroke="led(2)" />
    </g>

    <!-- face line-art (decorative) -->
    <g class="art">
      <path d="M402 222 L470 300" /><path d="M622 222 L554 300" />
      <path d="M432 372 L486 372" /><path d="M538 372 L592 372" />
      <path d="M432 372 L388 462" /><path d="M592 372 L636 458" />
      <path d="M318 290 A95 95 0 0 1 352 420" /><path d="M718 492 A95 95 0 0 1 712 600" />
      <path d="M296 548 A95 95 0 0 0 316 614" />
    </g>

    <!-- BUTTONS zone: bumpers, d-pad, ABXY, view, menu, share, home, M -->
    <g class="zone" :class="{ on: on('buttons') }" v-on="zoneEvents('buttons')">
      <path class="bump" d="M192 262 C204 228 262 208 352 202 L376 214 C292 220 230 240 210 272 Z" />
      <path class="bump" d="M832 262 C820 228 762 208 672 202 L648 214 C732 220 794 240 814 272 Z" />
      <circle cx="385" cy="545" r="74" class="hatch" />
      <path class="btn dpad" d="M360 478 Q360 468 370 468 H400 Q410 468 410 478 V520 H452 Q462 520 462 530 V560 Q462 570 452 570 H410 V612 Q410 622 400 622 H370 Q360 622 360 612 V570 H318 Q308 570 308 560 V530 Q308 520 318 520 H360 Z" />
      <path class="thin" d="M743 370 l28 28 m0 -28 l-28 28" />
      <g v-for="f in faces" :key="f.l"><circle :cx="f.x" :cy="f.y" r="31" class="btn" /><text :x="f.x" :y="f.y + 11" class="face">{{ f.l }}</text></g>
      <rect x="-11" y="-22" width="22" height="44" rx="11" class="btn" transform="translate(386 306) rotate(-40)" />
      <rect x="-11" y="-22" width="22" height="44" rx="11" class="btn" transform="translate(638 306) rotate(40)" />
      <text x="392" y="352" class="tag small">−</text><text x="632" y="352" class="tag small">+</text>
      <rect x="486" y="361" width="52" height="22" rx="11" class="btn" />
      <rect x="487" y="596" width="50" height="22" rx="11" class="btn" />
      <text x="512" y="613" class="tag small">M</text>
      <circle :cx="HX" :cy="HY" r="32" class="btn" />
      <path class="thin" d="M494 300 L512 283 L530 300 M499 297 V312 H525 V297" />
    </g>

    <!-- LIGHTS zone, part 2: ring around Home (LED 2) and bars under it (LED 4) -->
    <g class="lights" :class="{ on: on('lights') }" v-on="zoneEvents('lights')">
      <circle :cx="HX" :cy="HY" r="44" class="hit" />
      <circle :cx="HX" :cy="HY" r="42" class="ring glowy" :stroke="led(1)" filter="url(#glow)" />
      <circle :cx="HX" :cy="HY" r="42" class="ring" :stroke="led(1)" />
      <g>
        <rect x="498" y="462" width="28" height="13" rx="6.5" class="bar glowy" :fill="led(3)" filter="url(#glow)" />
        <rect x="498" y="462" width="28" height="13" rx="6.5" class="bar" :fill="led(3)" />
        <rect x="484" y="448" width="56" height="42" class="hitbox" />
      </g>
    </g>

    <!-- STICKS zone -->
    <g class="zone" :class="{ on: on('sticks') }" v-on="zoneEvents('sticks')">
      <circle cx="265" cy="380" r="70" class="ring collar" /><circle cx="265" cy="380" r="60" class="cap" />
      <circle cx="265" cy="380" r="40" class="ring thin top" />
      <path class="thin top" d="M265 330 v20 M265 410 v20 M215 380 h20 M295 380 h20" />
      <circle cx="638" cy="530" r="70" class="ring collar" /><circle cx="638" cy="530" r="60" class="cap" />
      <circle cx="638" cy="530" r="38" class="ring top" />
    </g>

    <!-- PADDLES zone: floating below the controller, not touching it -->
    <g class="zone paddles" :class="{ on: on('paddles') }" v-on="zoneEvents('paddles')">
      <g filter="url(#float)">
        <path class="paddle" d="M412 712 Q412 700 424 700 H476 Q488 700 488 712 V770 L462 812 Q458 818 450 818 Q442 818 438 812 L412 770 Z" />
        <path class="paddle" d="M536 712 Q536 700 548 700 H600 Q612 700 612 712 V770 L586 812 Q582 818 574 818 Q566 818 562 812 L536 770 Z" />
      </g>
      <line x1="450" y1="830" x2="450" y2="866" class="lead" /><line x1="574" y1="830" x2="574" y2="866" class="lead" />
      <circle cx="450" cy="892" r="24" class="badge" /><text x="450" y="900" class="tag">L4</text>
      <circle cx="574" cy="892" r="24" class="badge" /><text x="574" y="900" class="tag">R4</text>
    </g>
  </svg>
</template>

<style scoped>
/* The drawing's colours: the black pad (dark silver D-pad and shoulder
   buttons). Only these change for the white version. */
.pad {
  --s1: #25272d; --s2: #141519; --edge: #3c4049; --art: #4a4e58; --part: #2a2d33; --btn: #1b1c20; --line: #c9ccd3; --ink: #e6e7ea; --tag: #b5b8c0; --paddle: #d9dbe0; --paddle-edge: #9a9da6;
  --trig: var(--part); --bump: #4f535b; --bump-line: #a9adb6; --dpad: #4f535b; --dpad-line: #a9adb6; --cap: var(--btn); --collar: var(--line); --top: var(--line);
  width: 100%; height: 100%; user-select: none;
}
.pad.white { --s1: #f3f4f6; --s2: #c9ccd2; --edge: #ffffff; --art: #a3a7b0; --part: #dcdee3; --btn: #fafbfc; --line: #6d717b; --ink: #2b2d33; --tag: #565a64; --paddle: #e9ebee; --paddle-edge: #8f939c;
  /* As sold: clear triggers, gold shoulder buttons and D-pad, grey sticks with orange rings. */
  --trig: #e9ebee59; --bump: #a58a5c; --bump-line: #6f5a35; --dpad: #a58a5c; --dpad-line: #6f5a35; --cap: #868a92; --collar: #f0562f; --top: #c3c6cc; }
.s1 { stop-color: var(--s1); } .s2 { stop-color: var(--s2); }
.shell { fill: url(#shell); stroke: var(--edge); stroke-width: 3; }
.art path { fill: none; stroke: var(--art); stroke-width: 3; stroke-linecap: round; }
.zone { cursor: pointer; }
.zone path, .zone circle, .zone rect { fill: var(--part); stroke: var(--line); stroke-width: 4; transition: fill 0.15s, stroke 0.15s; }
.zone .cap { fill: var(--cap); stroke: none; }
.zone .ring { fill: none; }
.zone .thin { fill: none; stroke-width: 3; }
.zone .hatch { fill: url(#hatch); stroke: none; }
.zone .btn { fill: var(--btn); }
.zone .trig { fill: var(--trig); }
.zone .bump { fill: var(--bump); stroke: var(--bump-line); }
.zone .dpad { fill: var(--dpad); stroke: var(--dpad-line); }
.zone .collar { stroke: var(--collar); }
.zone .top { stroke: var(--top); }
.white .zone.on .cap, .white .zone:hover .cap { fill: color-mix(in srgb, var(--accent, #e0463f) 55%, var(--cap)); }
.white .zone .collar { stroke-width: 7; }
.white .trig + .trig ~ .tag { fill: #e6e7ea; }
.zone .paddle { fill: var(--paddle); stroke: var(--paddle-edge); stroke-width: 3; }
.zone .lead { stroke: #6a6e78; stroke-width: 2; }
.zone .badge { fill: #24262c; stroke: #6a6e78; stroke-width: 2; }
.zone text { font: 700 26px system-ui, sans-serif; text-anchor: middle; fill: var(--ink); stroke: none; pointer-events: none; }
.zone .face { font-size: 34px; }
.zone .tag { font-size: 20px; fill: var(--tag); }
.zone .badge + .tag { fill: #b5b8c0; }
.zone .tag.small { font-size: 22px; }
.zone:hover path, .zone:hover circle:not(.cap):not(.hatch), .zone:hover rect { stroke: var(--accent, #e0463f); }
.zone.on path, .zone.on circle:not(.cap):not(.hatch):not(.badge), .zone.on rect { stroke: var(--accent, #e0463f); }
.zone.on .btn, .zone.on > path:not(.thin) { fill: color-mix(in srgb, var(--accent, #e0463f) 30%, var(--btn)); }
.zone.on .paddle { fill: var(--accent, #e0463f); }
.zone.on .badge { fill: var(--accent, #e0463f); stroke: var(--accent, #e0463f); }
.zone.on text { fill: #fff; }
.white .zone.on:not(.paddles) text { fill: var(--ink); }
.lights { cursor: pointer; }
.lights .band { fill: none; stroke-width: 30; stroke-linecap: round; stroke-linejoin: round; opacity: 0.55; }
.lights .band.core { stroke-width: 10; opacity: 0.95; }
.lights .ring { fill: none; stroke-width: 7; }
.lights .glowy { stroke-width: 12; opacity: 0.8; }
.lights .bar { stroke: none; }
.lights .hit { fill: none; stroke: transparent; stroke-width: 22; pointer-events: stroke; }
.lights .hitbox { fill: transparent; stroke: none; }
.lights:hover .hit, .lights.on .hit { stroke: var(--accent, #e0463f); stroke-opacity: 0.3; }
.lights.on .band.core { stroke-width: 16; }
</style>
