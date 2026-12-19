// Short explanations shown when hovering the (i) next to a setting.
// Keyed by the setting's label. Plain language; edit freely.
export const HELP: Record<string, string> = {
  // sticks & triggers
  "Deadzone": "Ignores small movements. The first value is how far you must move before anything registers (stops drift); the second is where it counts as fully pushed.",
  "Anti-deadzone": "Some games add their own deadzone. This makes the controller start its output a bit above zero to cancel it out, so small movements still register in-game.",
  "Response curve": "How stick or trigger movement maps to output. Linear is 1:1. Concave/convex makes small movements finer (or coarser). S-curve is fine in the middle and fast at the ends. Custom lets you drag the points.",
  "Strength": "How strongly the curve bends. 50 is a straight line; further from 50 bends more.",
  "Trajectory": "The stick's outer limit. Circle keeps output inside a circle (no extra speed on diagonals); Raw passes the stick's own range through, so corners can reach full on both axes.",
  "Output": "What this stick (or motion) controls: a stick, the direction buttons/keys, or the mouse.",
  "Mouse speed (DPI)": "Cursor speed when the output is the mouse. Higher is faster.",
  "Direction keys": "The buttons or keys sent for up, down, left, right and stick-click when the output is direction buttons.",
  "X / Y sensitivity balance": "Makes horizontal or vertical movement more sensitive than the other. 50 is equal.",
  "Invert X": "Swaps left and right.",
  "Invert Y": "Swaps up and down.",
  "Hair trigger": "Makes the trigger fire with a tiny press, and release as soon as you let go a little. Great for shooters. Adaptive follows your finger; fixed uses set points.",
  "Hair trigger range": "The part of the trigger's travel where hair trigger works.",
  "Live position": "Live from the controller: grey is how far you're physically pushing, red is what the controller sends to games after deadzones and curves. The green dot on the curve graph shows the same thing.",
  // buttons
  "Acts as": "What the button does when pressed. It can press up to three things at once: controller buttons, keyboard keys, or mouse actions.",
  "Turbo": "Repeats the button automatically while you hold it.",
  "Turbo speed": "How many presses per second turbo sends.",
  "Continuous trigger": "Keeps the button held down after one press, until you press it again.",
  // macros
  "Macro": "Plays a recorded sequence of presses when you press the paddle. Turning this on replaces the paddle's normal mapping.",
  "Runs on": "Single press runs the macro on a tap; long press only when held.",
  "Repeat while held": "Keeps looping the macro while the paddle is held.",
  "Steps": "Each step presses one button or key: hold is how long it's pressed, gap is the wait before the next step (milliseconds).",
  // motion
  "Activate": "When motion control is on: always, only while a button is held, or toggled by a button.",
  "Activate button": "The button that switches motion control on (held or toggled, depending on Activate).",
  "X axis follows": "Which way of turning the controller moves left/right: yaw (turn like a steering wheel lying flat) or roll (tilt like a steering wheel).",
  // vibration
  "Left grip": "Strength of the big rumble motor in the left grip.",
  "Right grip": "Strength of the small rumble motor in the right grip.",
  // lights
  "Animation slot (M + left stick ←/→ on the pad)": "The controller stores four light effects. This picks which one is showing; you can also switch on the pad itself.",
  "Preview on the controller": "Animates the light effect on the picture above. Turn off to see one keyframe at a time while editing.",
  "Presets": "Ready-made effects, the same as GameSir Connect's. Picking one replaces this slot's keyframes and speed.",
  "Brightness": "0 turns the lights off.",
  "Speed": "How fast the effect moves from one keyframe to the next.",
  "Audio reactive": "Makes the lights react to sound.",
  "Pick up to wake": "Lights wake when you pick the controller up.",
  "Sleep when inactive for": "Lights turn off after this long without use.",
};

export function helpFor(label: string): string | undefined {
  if (label.startsWith("Keyframes")) return "An effect is a list of up to 8 colour sets (keyframes). The lights blend from one to the next. One keyframe = a steady colour.";
  if (label.startsWith("LED colours")) return "Colours of the four light zones for this keyframe: 1 left grip, 2 ring around Home, 3 right grip, 4 the dot under Home.";
  return HELP[label];
}
