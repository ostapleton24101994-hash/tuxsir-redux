// What the numbers from a health check mean (measured in tuxsir-core's
// health.rs). Everything a person reads on the health page is decided here.
export interface StickResult {
  x: number; y: number; offset: number; jitter: number; steady: boolean;
  spots?: [number, number][]; reach: number | null; weakest: number | null; edge?: (number | null)[];
}
export interface TriggerResult { reach: number | null; released: number }
export interface Report { left: StickResult; right: StickResult; lt: TriggerResult; rt: TriggerResult; rate: number | null }
export interface Past extends Report { when: string }
export interface LiveStick { at: [number, number]; done: number; edge: (number | null)[] }
export interface Progress {
  step: "rest" | "roll" | "squeeze" | "done"; done: number; touched: boolean; quiet: boolean;
  left: LiveStick; right: LiveStick; lt: [number, number, boolean]; rt: [number, number, boolean]; report: Report | null;
}

export type Mark = "ok" | "warn" | "none";
export interface Line { label: string; text: string; mark: Mark; problem?: string }

const EIGHTHS = ["right", "lower right", "bottom", "lower left", "left", "upper left", "top", "upper right"];
const direction = (deg: number) => EIGHTHS[Math.round(deg / 45) % 8];

/** Added on top of the furthest rest position: a stick doesn't
 * always settle in the same place (0.8-3.5% on one pad within an hour). */
const MARGIN = 4;
export const neededDeadzone = (r: StickResult) => Math.min(100, Math.ceil(r.offset) + MARGIN);

export interface Advice { text: string; use: number | null }
export function deadzoneAdvice(r: StickResult, now: number): Advice {
  if (!r.steady) return { text: "The stick kept moving, so there's no suggestion. Check again with the controller lying still.", use: null };
  const need = neededDeadzone(r);
  if (now < need) return { text: r.offset >= now ? `Your ${now}% deadzone doesn't hide the drift. ${need}% would.` : `Your ${now}% deadzone only just covers it. ${need}% is safer.`, use: need };
  if (now <= need + 2) return { text: `Your ${now}% deadzone is right for this stick. Keep it.`, use: null };
  return { text: `You could go lower for finer aim: ${now}% → ${need}%`, use: need };
}

export function stickLines(name: string, r: StickResult, deadzone: number): Line[] {
  const off = `${r.offset < 1 ? r.offset : Math.round(r.offset)}% off centre`;
  // Where it leans, when it leans enough to matter.
  const lean = r.offset >= 2 ? `, towards the ${direction((Math.atan2(r.y, r.x) * 180) / Math.PI + 360)}` : "";
  const drifts = r.steady && r.offset >= deadzone;
  const out: Line[] = [
    r.steady
      ? { label: "Rests at", text: off + lean, mark: drifts ? "warn" : "ok", problem: drifts ? `The ${name} drifts: it rests ${off}, past its ${deadzone}% deadzone.` : undefined }
      : { label: "Rests at", text: "Not measured", mark: "none" },
    !r.steady
      ? { label: "Steadiness", text: "Kept moving", mark: "warn", problem: `The ${name} kept moving while it should rest. If nobody touched it, it's worn.` }
      : r.jitter <= 2 ? { label: "Steadiness", text: "Very steady", mark: "ok" }
      : r.jitter <= 4 ? { label: "Steadiness", text: "Steady", mark: "ok" }
      : { label: "Steadiness", text: `Wobbles by ${Math.round(r.jitter / 1.28)}%`, mark: "warn", problem: `The ${name} wobbles by itself at rest.` },
  ];
  if (r.reach === null) out.push({ label: "Reaches the edge", text: "Not measured", mark: "none" });
  else if (r.reach >= 95) out.push({ label: "Reaches the edge", text: r.reach >= 100 ? "100% all round" : `${r.reach}% or more all round`, mark: "ok" });
  else {
    const at = direction(r.weakest ?? 0);
    out.push({ label: "Reaches the edge", text: `Only ${r.reach}% at the ${at}`, mark: "warn", problem: `The ${name} only reached ${r.reach}% at the ${at}. Check again, pressing firmly against the edge.` });
  }
  return out;
}

export function triggerLine(name: string, t: TriggerResult): Line {
  if (t.reach === null) return { label: name, text: "Not measured", mark: "none" };
  if (t.reach < 97) return { label: name, text: `Only ${t.reach}%`, mark: "warn", problem: `${name} only reached ${t.reach}%. Check again, squeezing it all the way.` };
  if (t.released > 2) return { label: name, text: `Stays at ${t.released}%`, mark: "warn", problem: `${name} doesn't go all the way back: it stays at ${t.released}%.` };
  return { label: name, text: `${t.reach}%`, mark: "ok" };
}

export function rateLine(rate: number | null, set: number): Line {
  if (rate === null) return { label: "Speed", text: "", mark: "none" };
  if (rate >= set * 0.95) return { label: "Speed", text: `Matches your ${set} Hz setting`, mark: "ok" };
  return { label: "Speed", text: `Your setting is ${set} Hz`, mark: "warn", problem: `Updates come slower than your ${set} Hz setting. Try another USB port or cable.` };
}

/** The line at the top of the results. */
export function verdict(r: Report, lines: Line[]): { title: string; text: string; problems: string[]; ok: boolean } {
  const problems = [...new Set(lines.filter((l) => l.problem).map((l) => l.problem!))];
  if (problems.length) return { title: problems.length === 1 ? "One thing to look at" : `${problems.length} things to look at`, text: problems.length === 1 ? problems[0] : "", problems: problems.length > 1 ? problems : [], ok: false };
  const missed = lines.filter((l) => l.mark === "none" && l.label !== "Speed").length;
  if (missed) return { title: "No problems found", text: "Some of it was skipped, so this isn't the whole picture.", problems: [], ok: true };
  const off = [["left", r.left.offset], ["right", r.right.offset]].filter(([, o]) => (o as number) >= 4).map(([n]) => n);
  if (!off.length) return { title: "Healthy", text: "Both sticks rest near the centre and everything reaches its full range.", problems: [], ok: true };
  return { title: "Healthy", text: `${off.length === 2 ? "Both sticks rest" : `The ${off[0]} stick rests`} a little off centre, but your deadzone hides it. Games won't see any drift.`, problems: [], ok: true };
}

// ---- drawings: 45 units is full travel
export function edgePath(edge: (number | null)[]): string {
  let d = "", pen = false;
  edge.forEach((r, i) => {
    if (r === null) { pen = false; return; }
    const a = (i + 0.5) * (360 / edge.length) * (Math.PI / 180), l = r * 45;
    d += `${pen ? "L" : "M"}${(Math.cos(a) * l).toFixed(2)} ${(Math.sin(a) * l).toFixed(2)}`;
    pen = true;
  });
  return d && edge.every((r) => r !== null) ? d + "Z" : d;
}
export const HAND = [{ key: "left", stick: "left_stick", name: "left stick", title: "Left stick", c: "#338ced" }, { key: "right", stick: "right_stick", name: "right stick", title: "Right stick", c: "#e76624" }] as const;

// ---- guided calibration (calibrate.rs)
export interface Calibration {
  stage: "hold" | "release" | "centre" | "range" | "settle" | "done"; held: number; pressed: string[]; quiet: boolean;
  centre_touched: boolean; complete: boolean; left: LiveStick; right: LiveStick; lt: [number, number]; rt: [number, number];
  before: Motion | null; after: Motion | null;
}
export interface Motion { drift: number; tilt: number }
