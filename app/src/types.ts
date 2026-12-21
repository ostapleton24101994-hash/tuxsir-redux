// Mirrors tuxsir-core's Profile / Lights (same names as the CLI and TOML files).
export interface Range { initial: number; max: number }
export interface Curve { preset: string; strength: number; points: [number, number][] }
export interface DirectionKeys { up: string; down: string; left: string; right: string; centre: string }
export interface Shaping {
  deadzone: Range; anti_deadzone: Range; curve: Curve;
  invert_x: boolean; invert_y: boolean; xy_scale: number; mouse_dpi: number;
  output: string; direction_keys: DirectionKeys;
}
export interface Stick extends Shaping { trajectory: string }
export interface Trigger { deadzone: Range; anti_deadzone: Range; hair_trigger: { mode: string; initial: number; max: number }; curve: Curve }
export interface Button { turbo: boolean; turbo_hz: number; map: string[]; continuous: boolean }
export interface MacroAction { key: string; hold_ms: number; gap_ms: number }
export interface Macro { enabled: boolean; long_press: boolean; repeat: boolean; actions: MacroAction[] }
export interface Motion extends Shaping { activate: string; activate_button: string; x_axis: string }
export interface Profile {
  report_rate: string;
  vibration: { left: number; right: number };
  swap_abxy: boolean;
  left_stick: Stick; right_stick: Stick;
  lt: Trigger; rt: Trigger;
  buttons: Record<string, Button>;
  macros: { l4: Macro; r4: Macro };
  motion: { aim: Motion; tilt: Motion };
}
export interface Keyframe { led1: string; led2: string; led3: string; led4: string }
export interface Slot { speed: number; brightness: number; keyframes: Keyframe[] }
export interface Lights { active_slot: number; audio_reactive: boolean; pick_up_to_wake: boolean; sleep_minutes: number; slots: Slot[] }

/** Colours a controller can come in, as shown on buttons. */
export const SWATCH: Record<string, string> = { Black: "#1b1c20", White: "#f1f2f5" };

export type Zone = "sticks" | "triggers" | "buttons" | "paddles" | "lights";
export type SectionId = Zone | "motion" | "vibration";

export const BUTTON_LABELS: Record<string, string> = {
  lb: "LB", rb: "RB", a: "A", b: "B", x: "X", y: "Y", up: "D-pad ↑", down: "D-pad ↓", left: "D-pad ←", right: "D-pad →",
  view: "View", menu: "Menu", share: "Share", home: "Home", l3: "L3", r3: "R3", l4: "L4", r4: "R4",
};
