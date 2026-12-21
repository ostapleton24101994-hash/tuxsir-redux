<script setup lang="ts">
// Controller health: a guided check (hands off, roll the sticks, squeeze the
// triggers), then the results. It only listens to the controller; the one
// thing that changes a setting is the "Use x%" button, a normal undoable edit.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { profile, status, toast, profileLabel } from "../store";
import { deadzoneAdvice, neededDeadzone, rateLine, stickLines, triggerLine, verdict, type Past, type Progress, type Report, type StickResult } from "../health";
import LiveHint from "./LiveHint.vue";
const emit = defineEmits<{ close: [] }>();

const now = ref<Progress | null>(null);
const report = ref<Report | null>(null);
const past = ref<Past[]>([]);
const failed = ref("");
let timer: ReturnType<typeof setTimeout> | undefined;
let run = 0; // answers from an earlier run are dropped

async function start() {
  const mine = ++run;
  clearTimeout(timer);
  now.value = null; report.value = null; failed.value = "";
  try { await invoke("health_start"); } catch (e) { if (mine === run) failed.value = String(e); return; }
  if (mine === run) poll(mine);
}
async function poll(mine: number) {
  try {
    const p = await invoke<Progress>("health_state");
    if (mine !== run) return;
    now.value = p;
    if (p.report) {
      report.value = p.report;
      past.value = await invoke<Past[]>("health_history").catch(() => []);
      invoke("health_stop");
      return;
    }
  } catch (e) { if (mine === run) failed.value = String(e); return; }
  timer = setTimeout(() => poll(mine), 40);
}
const skip = () => invoke("health_skip").catch(() => {});
onMounted(start);
onUnmounted(() => { run++; clearTimeout(timer); invoke("health_stop"); });

// ---- during the check
const STEPS = [
  { id: "rest", title: "1. Hands off", say: "Put the controller down and don't touch it" },
  { id: "roll", title: "2. Roll the sticks", say: "Push both sticks to the edge and roll them round slowly, twice" },
  { id: "squeeze", title: "3. Squeeze the triggers", say: "Squeeze LT and RT all the way, then let go" },
] as const;
const stepNo = computed(() => STEPS.findIndex((s) => s.id === (now.value?.step ?? "rest")));
const ABOUT = {
  rest: "Finds where the sticks rest and whether they move by themselves. It takes 5 seconds, and starts over if you touch a stick.",
  roll: "The line shows how far each stick has reached. It moves to the next step by itself when both have been round twice.",
  squeeze: "Checks that each trigger reaches the end and goes all the way back. One at a time is fine.",
} as const;

// ---- drawings: 45 units is full travel
const DEG = Math.PI / 180;
function edgePath(edge: (number | null)[]): string {
  let d = "", pen = false;
  edge.forEach((r, i) => {
    if (r === null) { pen = false; return; }
    const a = (i + 0.5) * (360 / edge.length) * DEG, l = r * 45;
    d += `${pen ? "L" : "M"}${(Math.cos(a) * l).toFixed(2)} ${(Math.sin(a) * l).toFixed(2)}`;
    pen = true;
  });
  return d && edge.every((r) => r !== null) ? d + "Z" : d;
}
const HAND = [{ key: "left", stick: "left_stick", name: "left stick", title: "Left stick", c: "#338ced" }, { key: "right", stick: "right_stick", name: "right stick", title: "Right stick", c: "#e76624" }] as const;

// ---- results
const sides = computed(() => {
  const r = report.value;
  if (!r) return [];
  return HAND.map((h) => {
    const s = r[h.key] as StickResult, dz = profile[h.stick].deadzone.initial;
    const advice = deadzoneAdvice(s, dz), need = neededDeadzone(s);
    // Close-up of the centre: wide enough for every ring and dot.
    const k = 45 / Math.max(12, dz * 1.15, s.offset * 1.15, (advice.use ?? 0) * 1.15);
    return { ...h, lines: stickLines(h.name, s, dz), advice, need, dz, edge: edgePath(s.edge ?? []), k, dots: (s.spots ?? []).map(([x, y]) => ({ x: (x / 1.28) * k, y: (y / 1.28) * k })) };
  });
});
const triggers = computed(() => (report.value ? [{ ...triggerLine("LT", report.value.lt), reach: report.value.lt.reach ?? 0 }, { ...triggerLine("RT", report.value.rt), reach: report.value.rt.reach ?? 0 }] : []));
const released = computed(() => { const r = report.value; return !!r && r.lt.reach !== null && r.rt.reach !== null && r.lt.released <= 2 && r.rt.released <= 2; });
const speed = computed(() => rateLine(report.value?.rate ?? null, Number(profile.report_rate)));
const top = computed(() => (report.value ? verdict(report.value, [...sides.value.flatMap((s) => s.lines), ...triggers.value, speed.value]) : null));
const where = computed(() => (status.layer === "shift" ? "the shift layer" : profileLabel(status.activeProfile)));

function use(stick: "left_stick" | "right_stick", name: string, v: number) {
  const dz = profile[stick].deadzone;
  dz.initial = v;
  if (dz.max <= v) dz.max = Math.min(100, v + 1);
  toast(`${name[0].toUpperCase() + name.slice(1)} deadzone set to ${v}% in ${where.value} (Ctrl+Z to undo)`, "ok");
}

// Drift over time: the last check of each day, spaced by date.
const W = { l: 34, r: 300, t: 14, b: 118 };
const chart = computed(() => {
  const days = new Map<string, Past>();
  for (const p of past.value) days.set(p.when.slice(0, 10), p);
  const list = [...days.entries()].slice(-12).map(([day, p]) => ({ day, t: Date.parse(day + "T12:00"), p }));
  if (!list.length) return null;
  const dz = HAND.map((h) => profile[h.stick].deadzone.initial);
  const most = Math.max(10, ...list.flatMap(({ p }) => [p.left.offset, p.right.offset]), ...dz);
  const max = Math.ceil(most / 5) * 5;
  const t0 = list[0].t, t1 = list[list.length - 1].t;
  const X = (t: number) => (t1 === t0 ? W.r : W.l + 8 + ((t - t0) / (t1 - t0)) * (W.r - W.l - 8));
  const Y = (v: number) => W.b - (v / max) * (W.b - W.t);
  const date = (t: number) => new Date(t).toLocaleDateString(undefined, { day: "numeric", month: "short" });
  const series = HAND.map((h) => ({ c: h.c, title: h.title, dots: list.map(({ t, p }) => ({ x: X(t), y: Y(p[h.key].offset), tip: `${h.title}, ${date(t)}: ${p[h.key].offset}% off centre` })) }));
  // Labels at the right end, kept from sitting on top of each other.
  const ends = [
    ...series.map((s, i) => ({ y: s.dots[s.dots.length - 1].y, text: ["Left", "Right"][i], dim: false })),
    ...(dz[0] === dz[1] ? [{ y: Y(dz[0]), text: "deadzone", dim: true }] : dz.map((d, i) => ({ y: Y(d), text: ["left", "right"][i] + " deadzone", dim: true }))),
  ].sort((a, b) => a.y - b.y);
  for (let i = 1; i < ends.length; i++) ends[i].y = Math.max(ends[i].y, ends[i - 1].y + 13);
  const over = ends[ends.length - 1].y - (W.b + 4);
  if (over > 0) for (let i = ends.length - 1, y = W.b + 4; i >= 0; i--, y -= 13) ends[i].y = Math.min(ends[i].y, y);
  const mid = max / 2;
  return { series, ends, single: list.length === 1, zones: [...new Set(dz)].map(Y), grid: [0, mid, max].map((v) => ({ y: Y(v), text: `${v}%` })), first: { x: X(t0), text: date(t0) }, last: { x: X(t1), text: date(t1) } };
});

async function save() {
  const r = report.value, i = status.info;
  if (!r || !top.value) return;
  const line = (l: { label: string; text: string }) => `  ${(l.label + ":").padEnd(18)}${l.text}`;
  const text = [
    "TuxSir Redux: controller health", new Date().toLocaleString(), i ? `${i.pad.model}, firmware ${i.firmware}, ${i.connection}` : "", "",
    `${top.value.title}. ${top.value.text}`.trim(), ...top.value.problems.map((p) => `- ${p}`), "",
    ...sides.value.flatMap((s) => [s.title, ...s.lines.map(line), line({ label: "Deadzone", text: `${s.dz}% in ${where.value}${s.advice.use !== null ? ` (suggested: ${s.advice.use}%)` : ""}` }), ""]),
    "Triggers", ...triggers.value.map(line), "",
    "Speed", r.rate === null ? "  Only measured on the cable" : `  ${r.rate} updates a second (setting: ${profile.report_rate} Hz)`, "",
  ].join("\n");
  try { toast(`Saved to ${await invoke<string>("health_save_report", { text })}`, "ok", 7000); }
  catch (e) { toast(`Couldn't save the report: ${e}`, "err"); }
}
</script>

<template>
  <div class="veil">
    <div class="dlg" role="dialog" aria-label="Controller health">
      <div class="dh">
        <h2>Controller health</h2>
        <span v-if="status.info" class="dim">{{ status.info.pad.name }}, {{ status.info.connection.startsWith("2.4") ? "by dongle" : "by cable" }}</span>
        <button class="close" aria-label="Close" @click="emit('close')">×</button>
      </div>

      <div v-if="failed" class="db">
        <div class="card verdict"><span class="ic bad">!</span><span><b>The check stopped</b><br /><span class="dim">{{ failed }}</span></span><span class="bt"><button class="go" :disabled="!status.connected" @click="start">Try again</button></span></div>
      </div>

      <div v-else-if="!report" class="db">
        <div class="steps">
          <div v-for="(s, i) in STEPS" :key="s.id" class="st" :class="{ now: i === stepNo }"><b><i v-if="i < stepNo" class="tick">✓ </i>{{ s.title }}</b>{{ i < stepNo ? "Done" : i === stepNo ? "Now" : "Next" }}</div>
        </div>
        <p class="do" aria-live="polite">{{ STEPS[Math.max(0, stepNo)].say }}</p>
        <LiveHint :stale="now?.quiet ?? false" />
        <div class="live">
          <template v-if="now?.step !== 'squeeze'">
            <div v-for="h in HAND" :key="h.key" class="card mid">
              <h3><i :style="{ background: h.c }"></i>{{ h.title }}</h3>
              <svg viewBox="-52 -52 104 104">
                <circle r="45" class="rim" /><path d="M-45 0H45M0 -45V45" class="axis" />
                <template v-if="now">
                  <path v-if="now.step === 'roll'" :d="edgePath(now[h.key].edge)" class="trace" :stroke="h.c" />
                  <circle :cx="now[h.key].at[0] * 45" :cy="now[h.key].at[1] * 45" r="3" :fill="h.c" class="dot" />
                </template>
              </svg>
              <div v-if="now?.step === 'roll'">
                <span v-if="now[h.key].done >= 1" class="ok">All the way round, twice</span>
                <span v-else>{{ now[h.key].done > 0 ? `Keep going, ${Math.floor(now[h.key].done * 100)}% done` : "Waiting for you to start" }}</span>
              </div>
            </div>
          </template>
          <template v-else>
            <div v-for="t in (['lt', 'rt'] as const)" :key="t" class="card mid">
              <h3>{{ t.toUpperCase() }}</h3>
              <div class="pull"><div class="bar"><i :style="{ width: (now[t][0] / 255) * 100 + '%' }"></i><u v-if="now[t][1]" :style="{ left: `calc(${(now[t][1] / 255) * 100}% - 2px)` }"></u></div>
                <div class="big">{{ Math.round((now[t][0] / 255) * 100) }}%</div></div>
              <span v-if="now[t][2]" class="ok">Done</span>
              <span v-else>{{ now[t][1] >= 250 ? "Now let go" : now[t][1] > 12 ? "All the way to the end" : "Waiting for you to squeeze" }}</span>
            </div>
          </template>
          <div class="card side">
            <h3>What it does</h3>
            <p class="dim">{{ ABOUT[STEPS[Math.max(0, stepNo)].id] }}</p>
            <template v-if="stepNo <= 0">
              <div class="bar"><i :style="{ width: (now?.done ?? 0) * 100 + '%' }"></i></div>
              <p v-if="now?.touched" class="dim">A stick moved, so it started over.</p>
            </template>
            <p class="dim">This only listens. Nothing on the controller changes.</p>
            <span class="acts"><button @click="start">Start again</button><button v-if="stepNo > 0" class="ghost" @click="skip">Skip this step</button></span>
          </div>
        </div>
      </div>

      <div v-else class="db">
        <div v-if="top" class="card verdict">
          <span class="ic" :class="{ bad: !top.ok }">{{ top.ok ? "✓" : "!" }}</span>
          <span><b>{{ top.title }}</b><br /><span v-if="top.text" class="dim">{{ top.text }}</span><ul v-if="top.problems.length" class="dim"><li v-for="p in top.problems" :key="p">{{ p }}</li></ul></span>
          <span class="bt"><button @click="save">Save report</button><button class="go" :disabled="!status.connected" @click="start">Check again</button></span>
        </div>
        <div class="two">
          <div v-for="s in sides" :key="s.key" class="card">
            <h3><i :style="{ background: s.c }"></i>{{ s.title }}</h3>
            <div class="plots">
              <div><svg viewBox="-50 -50 100 100"><circle r="45" class="rim" /><path d="M-45 0H45M0 -45V45" class="axis" /><path :d="s.edge" class="trace" :stroke="s.c" /></svg><small>Rolled round the edge</small></div>
              <div><svg viewBox="-50 -50 100 100"><rect x="-47" y="-47" width="94" height="94" rx="5" class="box" /><path d="M-47 0H47M0 -47V47" class="axis" />
                <circle :r="s.dz * s.k" class="ringnow" /><circle v-if="s.advice.use !== null" :r="s.need * s.k" class="ringnew" />
                <circle v-for="(d, i) in s.dots" :key="i" :cx="d.x" :cy="d.y" r="2.4" :fill="s.c" class="spot" /></svg><small>Hands off, centre zoomed in</small></div>
            </div>
            <div v-for="l in s.lines" :key="l.label" class="f"><span>{{ l.label }}</span><span :class="l.mark">{{ l.text }}</span></div>
            <div class="sug"><span>{{ s.advice.text }}<br /><small>{{ s.advice.use !== null ? "Dashed ring: now. Solid ring: suggested." : "Dashed ring: your deadzone now." }}</small></span>
              <button v-if="s.advice.use !== null" :disabled="!status.connected" :title="`Sets the deadzone in ${where}`" @click="use(s.stick, s.name, s.advice.use)">Use {{ s.advice.use }}%</button></div>
          </div>
        </div>
        <div class="three">
          <div class="card">
            <h3>Triggers</h3>
            <div class="trig"><template v-for="t in triggers" :key="t.label"><div class="f bare"><span>{{ t.label }} reaches</span><span :class="t.mark">{{ t.text }}</span></div><div class="bar"><i :style="{ width: t.reach + '%' }"></i></div></template></div>
            <small v-if="released">Both go all the way back when released.</small>
          </div>
          <div class="card">
            <h3>Speed</h3>
            <template v-if="report.rate !== null"><div class="big">{{ report.rate }} <span class="dim">updates a second</span></div><div :class="speed.mark">{{ speed.text }}</div></template>
            <p v-else class="dim">Only measured on the cable. Through the dongle the count doesn't show the controller's real speed.</p>
          </div>
          <div class="card">
            <h3>Drift over time</h3>
            <svg v-if="chart" viewBox="0 0 392 140" class="chart" role="img" aria-label="How far off centre each stick rested at earlier checks">
              <g v-for="g in chart.grid" :key="g.text"><path :d="`M${W.l} ${g.y}H${W.r + 6}`" class="gridline" /><text x="28" :y="g.y + 4" text-anchor="end">{{ g.text }}</text></g>
              <path v-for="z in chart.zones" :key="z" :d="`M${W.l} ${z}H${W.r + 6}`" class="zone" />
              <template v-for="s in chart.series" :key="s.title">
                <path :d="'M' + s.dots.map((d) => `${d.x} ${d.y}`).join('L')" fill="none" :stroke="s.c" stroke-width="2" />
                <g v-for="d in s.dots" :key="d.x"><circle :cx="d.x" :cy="d.y" r="4" :fill="s.c" class="mark" /><circle :cx="d.x" :cy="d.y" r="9" fill="transparent"><title>{{ d.tip }}</title></circle></g>
              </template>
              <text v-for="e in chart.ends" :key="e.text" :x="W.r + 12" :y="e.y + 4" :class="{ lit: !e.dim }">{{ e.text }}</text>
              <text v-if="!chart.single" :x="chart.first.x" y="136" text-anchor="middle">{{ chart.first.text }}</text>
              <text :x="chart.last.x" y="136" text-anchor="middle">{{ chart.last.text }}</text>
            </svg>
            <small v-if="!chart">Nothing saved yet.</small>
            <small v-else-if="chart.single">Your first day of checks. Check again in a few weeks to see if it changes.</small>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.veil { position: fixed; inset: 0; background: #0009; display: grid; place-items: center; z-index: 20; }
.dlg { width: min(1020px, 95vw); max-height: 92vh; background: #1a1b1f; border: 1px solid #2f323a; border-radius: 14px; display: grid; grid-template-rows: auto minmax(0, 1fr); box-shadow: 0 20px 60px #000a; }
.dh { display: flex; align-items: center; gap: 12px; padding: 14px 20px 8px; }
.dh h2 { margin: 0; font-size: 19px; }
.close { margin-left: auto; background: none; border: 0; color: #aaa; font-size: 24px; padding: 0 6px; }
.db { overflow-y: auto; padding: 4px 20px 20px; display: flex; flex-direction: column; gap: 12px; }
.db > * { flex-shrink: 0; }
.dim, small { color: #a0a4ad; font-size: 12.5px; font-weight: 400; }
.card { background: #202227; border: 1px solid #2c2f37; border-radius: 10px; padding: 14px 16px; min-width: 0; }
h3 { margin: 0; font-size: 14.5px; display: flex; align-items: center; gap: 8px; }
h3 i { width: 9px; height: 9px; border-radius: 50%; }
.go { background: var(--accent, #e0463f); border-color: var(--accent, #e0463f); color: #fff; }
.ghost { background: transparent; }
.ok::before { content: "✓ "; color: #3ecf6e; font-weight: 700; }
.warn::before { content: "! "; color: #e9b949; font-weight: 800; }
.none { color: #a0a4ad; }
.tick { font-style: normal; color: #3ecf6e; }

.steps { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.st { padding: 10px 14px; border-radius: 10px; border: 1px solid #2c2f37; color: #a0a4ad; font-size: 13.5px; }
.st b { display: block; }
.st.now { border-color: var(--accent, #e0463f); background: #2a1d1f; color: #e6e7ea; }
.do { margin: 4px 0 0; text-align: center; font-size: 21px; font-weight: 650; }
.live { display: grid; grid-template-columns: 1fr 1fr 230px; gap: 12px; min-height: 318px; }
.mid { display: flex; flex-direction: column; align-items: center; gap: 8px; font-size: 13.5px; }
.mid h3 { align-self: flex-start; }
.mid svg { width: 230px; height: 230px; }
.pull { width: 100%; flex: 1; display: flex; flex-direction: column; justify-content: center; text-align: center; }
.side p { margin: 10px 0; }
.acts { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; }

.verdict { display: flex; align-items: center; gap: 14px; }
.verdict b { font-size: 17px; }
.verdict ul { margin: 4px 0 0; padding-left: 18px; }
.ic { width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; background: #17381f; color: #3ecf6e; font-weight: 800; font-size: 17px; flex-shrink: 0; }
.ic.bad { background: #3a2f1a; color: #e9b949; }
.bt { margin-left: auto; display: flex; gap: 8px; flex-shrink: 0; }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
.three { display: grid; grid-template-columns: 1fr 1fr 1.4fr; gap: 12px; }
.plots { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin: 8px 0; text-align: center; }
.plots svg { width: 100%; max-width: 180px; display: block; margin: 0 auto 4px; }
.f { display: flex; justify-content: space-between; gap: 10px; padding: 6px 0; border-top: 1px solid #2c2f37; font-size: 13.5px; }
.f > span:first-child { color: #a0a4ad; }
.f.bare { border: 0; padding: 0; }
.trig { margin-top: 10px; }
.sug { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-top: 8px; padding: 9px 12px; background: #17181c; border-radius: 8px; font-size: 13.5px; min-height: 56px; }
.sug button { flex-shrink: 0; }
.bar { position: relative; height: 8px; border-radius: 4px; background: #33363e; margin: 5px 0 10px; }
.bar i { display: block; height: 100%; background: #b9bdc6; border-radius: 4px; }
.bar u { position: absolute; top: -4px; width: 2px; height: 16px; background: #e6e7ea; }
.big { font-size: 26px; font-weight: 650; margin: 6px 0 2px; }
.three p { margin: 10px 0 0; }

.rim { fill: #101114; stroke: #555a65; stroke-width: 0.7; stroke-dasharray: 2 2; }
.box { fill: #101114; stroke: #33363e; stroke-width: 0.7; }
.axis { stroke: #2a2d34; stroke-width: 0.5; }
.trace { fill: none; stroke-width: 1.1; stroke-linejoin: round; stroke-linecap: round; }
.dot { stroke: #fff; stroke-width: 0.8; }
.spot { stroke: #101114; stroke-width: 0.6; }
.ringnow { fill: #ffffff0a; stroke: #a0a4ad; stroke-width: 0.8; stroke-dasharray: 2 2; }
.ringnew { fill: none; stroke: #e6e7ea; stroke-width: 1; }
.chart { width: 100%; display: block; margin-top: 6px; }
.chart text { fill: #a0a4ad; font-size: 11px; }
.chart text.lit { fill: #e6e7ea; font-size: 12px; }
.gridline { stroke: #33363e; }
.zone { stroke: #a0a4ad; stroke-dasharray: 3 3; }
.mark { stroke: #202227; stroke-width: 2; }
</style>
