// App state. For now it's filled from sample data (Owen's profile 2 via
// tuxsir-core); later the Rust side will load it from the controller.
import { reactive, ref } from "vue";
import sample from "./sample.json";
import type { Profile, Lights, SectionId } from "./types";

export const profile = reactive<Profile>(structuredClone(sample.profile) as unknown as Profile);
export const lights = reactive<Lights>(structuredClone(sample.lights) as unknown as Lights);
export const status = reactive({ connection: "Wired · XInput", firmware: "3.2.6", battery: 80, activeProfile: 2, live: false });
export const open = ref<SectionId | null>(null);

// Same list as tuxsir-core settings.rs: settings confirmed by capture or write.
const CONFIRMED = [
  "report_rate", "vibration.left", "left_stick.**", "right_stick.deadzone.initial",
  "lt.deadzone.initial", "lt.hair_trigger.mode", "lt.hair_trigger.initial",
  "buttons.*.turbo", "buttons.*.turbo_hz", "buttons.*.map", "buttons.*.continuous",
  "macros.l4.**", "motion.*.activate", "motion.aim.activate_button", "motion.aim.x_axis", "motion.aim.output",
  "lights.active_slot", "lights.audio_reactive", "lights.pick_up_to_wake", "lights.sleep_minutes",
  "lights.slots.*.speed", "lights.slots.*.brightness", "lights.slots.*.keyframes.1.*",
];
export function isConfirmed(path: string): boolean {
  const s = path.split(".");
  return CONFIRMED.some((pat) => {
    const p = pat.split(".");
    for (let i = 0; i < p.length; i++) {
      if (p[i] === "**") return true;
      if (s[i] === undefined || (p[i] !== "*" && p[i] !== s[i])) return false;
    }
    return p.length === s.length;
  });
}
