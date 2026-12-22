<script setup lang="ts">
// Guided calibration: walks through the controller's own button calibration.
// The app changes nothing; it follows along in the input stream (calibrate.rs)
// and finishes with a health check. The calibration itself can't be backed up.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { profile, status, whitePad } from "../store";
import { HAND, edgePath, stickLines, triggerLine, type Calibration, type Past } from "../health";
import HealthCheck from "./HealthCheck.vue";
import KeyGlyph from "./KeyGlyph.vue";
import LiveHint from "./LiveHint.vue";
import MiniPad from "./MiniPad.vue";
const emit = defineEmits<{ close: [] }>();

const kind = ref<"sticks" | "gyro" | null>(null);
const now = ref<Calibration | null>(null);
const failed = ref("");
const checking = ref(false); // the health check at the end
const last = ref<Past | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;
let run = 0;

onMounted(async () => { last.value = (await invoke<Past[]>("health_history").catch(() => [])).pop() ?? null; });
onUnmounted(() => { run++; clearTimeout(timer); if (!checking.value) invoke("health_stop"); });

async function start(k: "sticks" | "gyro") {
  const mine = ++run;
  clearTimeout(timer);
  kind.value = k; now.value = null; failed.value = "";
  try { await invoke("calibrate_start", { kind: k }); } catch (e) { if (mine === run) failed.value = String(e); return; }
  if (mine === run) poll(mine);
}
async function poll(mine: number) {
  try {
    const p = await invoke<Calibration>("calibrate_state");
    if (mine !== run) return;
    now.value = p;
    if (p.stage === "done") { invoke("health_stop"); return; }
  } catch (e) { if (mine === run) failed.value = String(e); return; }
  timer = setTimeout(() => poll(mine), 40);
}

const stage = computed(() => now.value?.stage ?? "hold");
/** Between the first buttons and the last A, the controller is waiting. */
const halfway = computed(() => kind.value === "sticks" && ["release", "centre", "range"].includes(stage.value) && !failed.value);
function close() {
  if (halfway.value && !confirm("The controller is still in the middle of calibrating.\n\nIt's best to finish the steps first. If you stop now, its sticks and triggers may not work properly until you calibrate again. Close anyway?")) return;
  emit("close");
}

const STEPS = ["1. Start it", "2. Hands off", "3. Full range"];
const stepNo = computed(() => ({ hold: 0, release: 0, centre: 1, range: 2, settle: 2, done: 3 })[stage.value]);
const COMBO = { sticks: [["View", "view"], ["Menu", "menu"], ["Home", "home"]], gyro: [["M", "m"], ["Share", "share"]] } as const;
const combo = computed(() => COMBO[kind.value ?? "sticks"]);
const down = (id: string) => stage.value !== "hold" || !!now.value?.pressed.includes(id);
const laps = (d: number) => Math.min(3, Math.floor(d * 3 + 0.001));
/** View and Menu without Home is the combo that changes mode. */
const noHome = computed(() => kind.value === "sticks" && stage.value === "hold" && !!now.value && ["view", "menu"].every((k) => now.value!.pressed.includes(k)) && !now.value.pressed.includes("home"));

// The last health check, and whether it's worth calibrating.
const lines = computed(() => (last.value ? [...stickLines("left stick", last.value.left, profile.left_stick.deadzone.initial), ...stickLines("right stick", last.value.right, profile.right_stick.deadzone.initial), triggerLine("LT", last.value.lt), triggerLine("RT", last.value.rt)] : []));
const needed = computed(() => lines.value.some((l) => l.mark === "warn"));
const rests = computed(() => lines.value.filter((l) => l.label === "Rests at"));
const lastDay = computed(() => (last.value ? new Date(last.value.when.slice(0, 10) + "T12:00").toLocaleDateString(undefined, { day: "numeric", month: "short" }) : ""));
</script>

<template>
  <HealthCheck v-if="checking" calibrated :before="last" @close="emit('close')" />
  <div v-else class="veil">
    <div class="dlg" role="dialog" aria-label="Guided calibration">
      <div class="dh">
        <h2>{{ kind === "gyro" ? "Gyro calibration" : "Guided calibration" }}</h2>
        <span v-if="status.info" class="dim">{{ status.info.pad.name }}, {{ status.info.connection.startsWith("2.4") ? "by dongle" : "by cable" }}</span>
        <button class="close" aria-label="Close" @click="close">×</button>
      </div>

      <div v-if="failed && kind" class="db">
        <div class="card verdict"><span class="ic bad">!</span><span><b>Lost track of the calibration</b><br /><span class="dim">{{ failed }}</span></span><span class="bt"><button class="go" :disabled="!status.connected" @click="start(kind)">Start again</button></span></div>
      </div>

      <!-- choose -->
      <div v-else-if="!kind" class="db">
        <div class="care"><b>!</b><span><b>Only calibrate if something is wrong.</b> It replaces the controller's own calibration, and TuxSir Redux can't back that up or undo it. You can always calibrate again.</span></div>
        <div class="two">
          <div class="card pick">
            <h3>Sticks and triggers</h3>
            <p class="dim">For sticks that drift or don't reach the edge, and triggers that don't reach the end. Takes about a minute.</p>
            <template v-if="last">
              <div v-for="(l, i) in rests" :key="i" class="f"><span>{{ HAND[i].title }} rests</span><span :class="l.mark">{{ l.text }}</span></div>
              <p class="dim">From your last health check, {{ lastDay }}. {{ needed ? "Calibrating may help." : "You don't need to calibrate." }}</p>
            </template>
            <p v-else class="dim">Run a health check first (Settings → Tools) to see whether you need this, and to compare afterwards.</p>
            <button :class="{ go: needed }" @click="start('sticks')">{{ last && !needed ? "Calibrate anyway" : "Calibrate" }}</button>
          </div>
          <div class="card pick">
            <h3>Gyro</h3>
            <p class="dim">For motion aiming that drifts by itself. Takes a few seconds, with the controller lying flat.</p>
            <button @click="start('gyro')">Calibrate gyro</button>
          </div>
        </div>
      </div>

      <!-- follow along -->
      <div v-else class="db">
        <div v-if="kind === 'sticks'" class="steps">
          <div v-for="(s, i) in STEPS" :key="s" class="st" :class="{ now: i === stepNo }"><b><i v-if="i < stepNo" class="tick">✓ </i>{{ s }}</b>{{ i < stepNo ? "Done" : i === stepNo ? "Now" : "Next" }}</div>
        </div>
        <LiveHint :stale="now?.quiet ?? false" />

        <template v-if="stage === 'hold' || stage === 'release' || stage === 'settle'">
          <p class="do" aria-live="polite">
            <template v-if="stage === 'settle'">Leave it lying still for a moment</template>
            <template v-else-if="stage === 'release'">Now let go</template>
            <template v-else-if="kind === 'gyro'">Lay the controller flat, then hold M and Share together</template>
            <template v-else>Hold View, Menu and Home together</template>
          </p>
          <div class="combo">
            <div class="card mid"><MiniPad :white="whitePad" :keys="stage === 'settle' ? [] : combo.map((c) => c[0])" class="bigpad" /></div>
            <div class="card side">
              <div class="light"><i class="home" :class="stage === 'hold' ? 'on' : kind === 'gyro' ? 'rb' : 'white'"></i><span><b>Home light</b><br /><span class="dim">{{ kind === "gyro" ? (stage === "hold" ? "will flash red and blue, briefly" : "flashes red and blue, briefly") : stage === "hold" ? "will flash white, slowly" : "flashes white, slowly" }}</span></span></div>
              <template v-if="stage !== 'settle'">
                <div class="keys"><span v-for="c in combo" :key="c[0]" :class="{ held: down(c[1]) }"><KeyGlyph :k="c[0]" /> {{ down(c[1]) ? "held" : c[0] }}</span></div>
                <div class="bar"><i :style="{ width: (now?.held ?? 0) * 100 + '%' }"></i></div>
              </template>
              <p v-if="noHome" class="warnline">Press Home too, or let go: View + Menu alone switches the controller to another mode.</p>
              <template v-else-if="kind === 'sticks'">
                <p class="dim">Press all three at the same moment, and keep your thumbs off the sticks.</p>
                <p class="dim">Close any game first: Home can also open Steam.</p>
              </template>
              <p v-else-if="stage === 'settle'" class="dim">Reading the motion sensors. Don't touch the controller, or the desk it's on.</p>
              <p v-else class="dim">Keep it still while you hold the buttons.</p>
              <button v-if="stage === 'hold'" class="ghost" @click="close">Cancel</button>
              <button v-else-if="stage === 'settle'" class="ghost" @click="start('gyro')">Start again</button>
            </div>
          </div>
        </template>

        <template v-else-if="kind === 'gyro' && now?.after">
          <div class="card verdict">
            <span class="ic" :class="{ bad: !now.complete }">{{ now.complete ? "✓" : "!" }}</span>
            <span v-if="now.complete"><b>The gyro is calibrated</b><br /><span class="dim">Lying flat and still, it now reads flat and still.</span></span>
            <span v-else><b>That didn't work</b><br /><span class="dim">The motion sensors are still off. Lay the controller on something flat and try again, holding until the Home light flashes.</span></span>
            <span class="bt"><button :class="{ go: !now.complete }" @click="start('gyro')">Calibrate again</button><button :class="{ go: now.complete }" @click="emit('close')">Done</button></span>
          </div>
          <div class="card">
            <h3>Lying flat and still</h3>
            <div class="ba hd"><span></span><span>Before</span><span></span><span>After</span></div>
            <div class="ba"><span>Turning it senses (0 is best)</span><span class="dim">{{ now.before?.drift ?? "Not measured" }}</span><span>→</span><span>{{ now.after.drift }}</span></div>
            <div class="ba"><span>Tilt it senses (0° is best)</span><span class="dim">{{ now.before ? `${now.before.tilt}°` : "Not measured" }}</span><span>→</span><span>{{ now.after.tilt }}°</span></div>
          </div>
        </template>

        <template v-else-if="stage === 'done' && now">
          <div class="card verdict">
            <span class="ic" :class="{ bad: !now.complete || now.centre_touched }">{{ now.complete && !now.centre_touched ? "✓" : "!" }}</span>
            <span v-if="now.complete && !now.centre_touched"><b>The Home light should be back on</b><br /><span class="dim">That's the calibration finished. A quick health check shows how it went.</span></span>
            <span v-else><b>Better do that again</b><br /><span class="dim">{{ now.centre_touched ? "A stick or trigger was being touched when you pressed A in step 2, so the centre may be off." : "A was pressed before both sticks had been round 3 times and both triggers were fully squeezed, so they may not reach the end." }}</span></span>
            <span class="bt"><button :class="{ go: !now.complete || now.centre_touched }" @click="start('sticks')">Calibrate again</button><button :class="{ go: now.complete && !now.centre_touched }" @click="checking = true">Check how it went</button></span>
          </div>
        </template>

        <template v-else-if="now">
          <p class="do" aria-live="polite"><template v-if="stage === 'centre'">Take your thumbs and fingers off, then press</template><template v-else>Squeeze both triggers fully, roll both sticks round 3 times, then press</template> <KeyGlyph k="A" class="a" /></p>
          <div class="live">
            <div v-for="h in HAND" :key="h.key" class="card mid">
              <h3><i :style="{ background: h.c }"></i>{{ h.title }}</h3>
              <svg viewBox="-52 -52 104 104">
                <circle r="45" class="rim" /><path d="M-45 0H45M0 -45V45" class="axis" />
                <path v-if="stage === 'range'" :d="edgePath(now[h.key].edge)" class="trace" :stroke="h.c" />
                <circle :cx="now[h.key].at[0] * 45" :cy="now[h.key].at[1] * 45" r="3" :fill="h.c" class="dot" />
              </svg>
              <span v-if="stage === 'centre'" :class="Math.hypot(...now[h.key].at) < 0.095 ? 'ok' : 'warn'">{{ Math.hypot(...now[h.key].at) < 0.095 ? "Not touched" : "Let go of the stick" }}</span>
              <span v-else :class="{ ok: now[h.key].done >= 1 }">{{ laps(now[h.key].done) }} of 3 times round</span>
            </div>
            <div class="card side">
              <div class="light"><i class="home" :class="stage === 'centre' ? 'white' : 'off'"></i><span><b>Home light</b><br /><span class="dim">{{ stage === "centre" ? "goes out when you press A" : "comes back on when you press A" }}</span></span></div>
              <p v-if="stage === 'centre'" class="dim">The controller remembers this as the centre, so don't touch the sticks or triggers.</p>
              <div v-else class="trig"><template v-for="t in (['lt', 'rt'] as const)" :key="t"><div class="f bare"><span>{{ t.toUpperCase() }}</span><span :class="{ ok: now[t][1] >= 250 }">{{ Math.round((now[t][1] / 255) * 100) }}%</span></div><div class="bar"><i :style="{ width: (now[t][0] / 255) * 100 + '%' }"></i><u v-if="now[t][1]" :style="{ left: `calc(${(now[t][1] / 255) * 100}% - 2px)` }"></u></div></template></div>
              <p v-if="stage === 'range' && now.left.done >= 1 && now.right.done >= 1 && now.lt[1] >= 250 && now.rt[1] >= 250" class="ok">All done. Let go, then press A</p>
              <p v-else-if="stage === 'range'" class="dim">Press firmly against the edge. Don't press A until everything has a tick.</p>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped src="./check.css"></style>
<style scoped>
.care { display: flex; gap: 12px; padding: 11px 14px; border-radius: 10px; background: #2c2410; border: 1px solid #57481f; font-size: 13.5px; }
.care > b { color: #e9b949; font-size: 18px; line-height: 1.1; }
.pick p { margin: 8px 0; }
.pick button { margin-top: 4px; }
.combo { display: grid; grid-template-columns: minmax(0, 1fr) 330px; gap: 12px; }
.mid .bigpad { width: 330px; height: auto; margin: auto; }
.side { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; }
.side p { margin: 0; }
.side .bar, .side .trig { width: 100%; margin: 0; }
.side .trig .bar { margin: 5px 0 10px; }
.light { display: flex; align-items: center; gap: 12px; }
.home { width: 38px; height: 38px; border-radius: 50%; background: #17181c; border: 3px solid #3a3d44; flex-shrink: 0; }
.home.on { border-color: #a0a4ad; }
.home.white { border-color: #fff; box-shadow: 0 0 14px #ffffff99; animation: blink 1.4s ease-in-out infinite; }
.home.rb { border-color: #ef4444 #ef4444 #3b82f6 #3b82f6; box-shadow: -6px -4px 12px #ef444466, 6px 4px 12px #3b82f666; animation: blink 0.4s ease-in-out infinite; }
@keyframes blink { 50% { opacity: 0.35; } }
@media (prefers-reduced-motion: reduce) { .home { animation: none !important; } }
.keys { display: flex; flex-wrap: wrap; gap: 14px; font-size: 13px; color: #a0a4ad; }
.keys span { display: inline-flex; align-items: center; gap: 5px; }
.keys .held { color: #3ecf6e; }
.warnline { color: #e9b949; font-size: 13px; }
.do .a { vertical-align: -4px; }
</style>
