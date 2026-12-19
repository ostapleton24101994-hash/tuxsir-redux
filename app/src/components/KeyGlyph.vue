<script setup lang="ts">
// One controller button drawn as a small inline glyph, for the shortcut hints.
// `k` is a key id from data/shortcuts.json (see its _about), with an optional
// ":ud" / ":lr" direction suffix.
import { computed } from "vue";

const props = defineProps<{ k: string }>();
const id = computed(() => props.k.split(":")[0]);
const dir = computed(() => props.k.split(":")[1] ?? "");
const FACE: Record<string, string> = { A: "#4caf50", B: "#e5484d", X: "#3b82f6", Y: "#eab308" };
const NAME: Record<string, string> = {
  A: "A", B: "B", X: "X", Y: "Y", LB: "LB", RB: "RB", LT: "LT", RT: "RT",
  LS: "press left stick", RS: "press right stick", Lstick: "left stick", Rstick: "right stick",
  Dpad: "D-pad", View: "View", Menu: "Menu", Home: "Home", Share: "Share", M: "M",
  L4: "L4 paddle", R4: "R4 paddle", Reset: "reset hole", any: "any of A B X Y LB RB LT RT",
};
const title = computed(() => NAME[id.value] + (dir.value === "ud" ? " up / down" : dir.value === "lr" ? " left / right" : ""));
</script>

<template>
  <span class="kg" :title="title">
    <!-- face buttons: coloured letter in a ring -->
    <svg v-if="FACE[id]" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10.5" fill="#1b1c20" :stroke="FACE[id]" stroke-width="2" />
      <text x="12" y="16.5" :fill="FACE[id]" class="t">{{ id }}</text>
    </svg>

    <!-- triggers: rounded-top shape -->
    <svg v-else-if="id === 'LT' || id === 'RT'" viewBox="0 0 30 24" class="wide">
      <path d="M4 21 V9 Q4 3 10 3 H20 Q26 3 26 9 V21 Z" class="body" />
      <text x="15" y="17" class="t sm">{{ id }}</text>
    </svg>

    <!-- bumpers and paddles: pill -->
    <svg v-else-if="['LB', 'RB', 'L4', 'R4'].includes(id)" viewBox="0 0 32 24" class="wide">
      <rect x="2" y="5" width="28" height="14" :rx="id.endsWith('4') ? 4 : 7" class="body" :class="{ paddle: id.endsWith('4') }" />
      <text x="16" y="16" class="t sm" :class="{ dark: id.endsWith('4') }">{{ id }}</text>
    </svg>

    <!-- stick click: cap with a press dot -->
    <svg v-else-if="id === 'LS' || id === 'RS'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10.5" class="body" />
      <circle cx="12" cy="12" r="6" fill="none" stroke="#6a6e78" stroke-width="1.5" />
      <text x="12" y="15.5" class="t xs">{{ id[0] }}</text>
      <path d="M12 0.5 v3 M10 2 l2 2 l2 -2" stroke="var(--accent, #e0463f)" stroke-width="1.6" fill="none" stroke-linecap="round" />
    </svg>

    <!-- stick move: cap with direction arrows -->
    <svg v-else-if="id === 'Lstick' || id === 'Rstick'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="7.5" class="body" />
      <text x="12" y="15" class="t xs">{{ id[0] }}</text>
      <g class="arr">
        <template v-if="dir !== 'lr'"><path d="M9 3.5 L12 0.8 L15 3.5" /><path d="M9 20.5 L12 23.2 L15 20.5" /></template>
        <template v-if="dir !== 'ud'"><path d="M3.5 9 L0.8 12 L3.5 15" /><path d="M20.5 9 L23.2 12 L20.5 15" /></template>
      </g>
    </svg>

    <!-- D-pad: cross with the used arms lit -->
    <svg v-else-if="id === 'Dpad'" viewBox="0 0 24 24" class="sq">
      <path d="M8.5 2 H15.5 V8.5 H22 V15.5 H15.5 V22 H8.5 V15.5 H2 V8.5 H8.5 Z" class="body" />
      <g fill="var(--accent, #e0463f)">
        <template v-if="dir !== 'lr'"><path d="M12 3.5 L14.5 7 H9.5 Z" /><path d="M12 20.5 L14.5 17 H9.5 Z" /></template>
        <template v-if="dir !== 'ud'"><path d="M3.5 12 L7 9.5 V14.5 Z" /><path d="M20.5 12 L17 9.5 V14.5 Z" /></template>
      </g>
    </svg>

    <!-- View: two overlapping windows -->
    <svg v-else-if="id === 'View'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10.5" class="body" />
      <rect x="6.5" y="7" width="8" height="6.5" rx="1" class="line" />
      <rect x="9.5" y="10.5" width="8" height="6.5" rx="1" class="line" fill="#1b1c20" />
    </svg>

    <!-- Menu: three lines -->
    <svg v-else-if="id === 'Menu'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10.5" class="body" />
      <path d="M7 8 H17 M7 12 H17 M7 16 H17" class="line" />
    </svg>

    <!-- Home: house, as printed on the pad -->
    <svg v-else-if="id === 'Home'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10.5" class="body" />
      <path d="M6.5 12 L12 6.8 L17.5 12 M8 11 V17 H16 V11" class="line" />
    </svg>

    <!-- Share: small capsule with an up arrow -->
    <svg v-else-if="id === 'Share'" viewBox="0 0 24 24" class="sq">
      <rect x="2" y="6" width="20" height="12" rx="6" class="body" />
      <path d="M12 15 V9 M9.5 11.2 L12 8.7 L14.5 11.2" class="line" />
    </svg>

    <!-- M: GameSir's function button -->
    <svg v-else-if="id === 'M'" viewBox="0 0 30 24" class="wide">
      <rect x="2" y="5" width="26" height="14" rx="7" class="body m" />
      <text x="15" y="16" class="t sm">M</text>
    </svg>

    <!-- reset pinhole -->
    <svg v-else-if="id === 'Reset'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10" fill="none" stroke="#6a6e78" stroke-width="1.5" stroke-dasharray="2 2" />
      <circle cx="12" cy="12" r="3" fill="#0c0d0f" stroke="#c9ccd3" stroke-width="1.5" />
    </svg>

    <!-- any turbo-capable button -->
    <svg v-else-if="id === 'any'" viewBox="0 0 24 24" class="sq">
      <circle cx="12" cy="12" r="10" fill="none" stroke="#c9ccd3" stroke-width="1.6" stroke-dasharray="3 2.4" />
      <text x="12" y="16" class="t xs">?</text>
    </svg>

    <span v-else class="fallback">{{ k }}</span>
  </span>
</template>

<style scoped>
.kg { display: inline-flex; align-items: center; height: 24px; vertical-align: middle; }
svg { height: 24px; overflow: visible; }
.sq { width: 24px; }
.wide { width: 30px; }
.body { fill: #26282e; stroke: #c9ccd3; stroke-width: 1.5; }
.body.m { stroke: var(--accent, #e0463f); }
.body.paddle { fill: #d9dbe0; stroke: #9a9da6; }
.line { fill: none; stroke: #e6e7ea; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
.arr path { fill: none; stroke: var(--accent, #e0463f); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
.t { font: 800 13px system-ui, sans-serif; text-anchor: middle; fill: #e6e7ea; }
.t.sm { font-size: 10px; }
.t.xs { font-size: 9px; }
.t.dark { fill: #1b1c20; }
.fallback { font: 600 12px system-ui; padding: 1px 6px; border: 1px solid #3a3d44; border-radius: 6px; }
</style>
