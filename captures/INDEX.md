# Captures

Captured on the Linux host with `dumpcap` (not `tshark`: Ubuntu's AppArmor profile for tshark blocks /dev/usbmon* and files under ~/Documents). Read them with `tshark -r - < file`.

The raw files stay private. **Published copies** are in `public/` as `NNN_name.pcapng.xz`, cleaned by `tools/sanitize_capture.py`: only the controller's traffic (its bus and device numbers; several if it re-enumerated), serial number zeroed, host details removed from the headers.

| File | Date | Bus | Controller address | What happened | Clean? |
|---|---|---|---|---|---|
| 000_rig_test_connect.pcapng | 2026-12-18 | usbmon3 | 3.5 (wired, XInput, 3537:1053) | Phase 1 rig test. GameSir Connect already open in the win10 VM; controller redirected into the VM via SPICE USB redirect; app detected the pad. No settings changed. ~75 s. | Yes: also usable as the baseline "connect + read full config" |
| 001_idle_30s.pcapng | 2026-12-18 | usbmon3 | 3.5 | Idle baseline: app open, pad in VM, nothing touched, 30 s. Only `0F F2 00` heartbeat (1/s) and `12 …` state stream (~1000/s, every packet differs). | Yes |
| 002_left_stick_deadzone_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Profile 2, Sticks → Left Stick → Deadzone "Initial" dragged 10 → 20. App wrote live while dragging (13, 22, 21, 22, 21, 20). | Yes |
| 003_left_stick_deadzone_initial_to_0.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 0 (passed through 48 on grab). | Yes |
| 004_left_stick_deadzone_initial_back_to_10.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider back to 10 (via 13, 10, 0, 13, 11, 10). Final bytes match the baseline exactly, so the pad is back to its original state. | Yes |
| 005_left_stick_deadzone_max.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left stick Deadzone "Max" 100 → 80 (via 84, 83, 81). | Yes |
| 006_left_stick_deadzone_max_back_to_100.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 80 → 100 (via 90, 92). Last write was a single byte, because the curve points already matched. Back to baseline. | Yes |
| 007_left_stick_antideadzone_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left stick Anti-Deadzone "Initial" 0 → 20 (via 17, 20, 21, 20). Curve y-points shift too. | Yes |
| 008_left_stick_antideadzone_initial_back_to_0.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 0. Bytes back to baseline. | Yes |
| 009_left_stick_antideadzone_max.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left stick Anti-Deadzone "Max" 100 → 80 (via 86). | Yes |
| 010_left_stick_antideadzone_max_back_to_100.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 80 → 100. Bytes back to baseline. | Yes |
| 011_left_stick_curve_preset2.pcapng | 2026-12-18 | usbmon3 | 3.5 | Curve Adjustment: button 1 → button 2 ("bends up"; a strength slider appears, default 100). | Yes |
| 012_left_stick_curve_preset2_slider.pcapng | 2026-12-18 | usbmon3 | 3.5 | Preset 2 strength slider 100 → 50 (via 51); graph goes straight. | Yes |
| 013_left_stick_curve_preset3.pcapng | 2026-12-18 | usbmon3 | 3.5 | Button 3 clicked; slider stays 50, graph straight. | Yes |
| 014_left_stick_curve_preset3_slider.pcapng | 2026-12-18 | usbmon3 | 3.5 | Preset 3 strength 50 → 100; graph becomes an S-curve. | Yes |
| 015_left_stick_curve_preset4.pcapng | 2026-12-18 | usbmon3 | 3.5 | Button 4 (custom): 3 draggable middle dots appear (screenshot 08). | Yes |
| 016_left_stick_curve_custom_drag_middle_point.pcapng | 2026-12-18 | usbmon3 | 3.5 | Custom: middle dot dragged up, (128,128) → (116,176). | Yes |
| 017_left_stick_curve_back_to_preset1.pcapng | 2026-12-18 | usbmon3 | 3.5 | Button 1 (linear) again. Bytes back to baseline exactly. | Yes |
| 018_left_stick_trajectory_raw.pcapng | 2026-12-18 | usbmon3 | 3.5 | Stick Trajectory Circle → Raw. | Yes |
| 019_left_stick_trajectory_back_to_circle.pcapng | 2026-12-18 | usbmon3 | 3.5 | Raw → Circle. Back to baseline. | Yes |
| 020_left_stick_adv_invert_x_on.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left Stick → Advanced Settings: Invert X off → on. | Yes |
| 021_left_stick_adv_invert_x_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Invert X on → off. | Yes |
| 022_left_stick_adv_invert_y_on.pcapng | 2026-12-18 | usbmon3 | 3.5 | Invert Y off → on. | Yes |
| 023_left_stick_adv_invert_y_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Invert Y on → off. | Yes |
| 024_left_stick_adv_xy_sensitivity.pcapng | 2026-12-18 | usbmon3 | 3.5 | Advanced: X/Y Sensitivity Scale 50 → 20 (towards Horizontal). | Yes |
| 025_left_stick_adv_xy_sensitivity_back_to_50.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 50 (via 47). | Yes |
| 026_left_stick_adv_deadzone2_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Advanced Settings "Deadzone" Initial 10 → 20. Wrote offset 553: the same byte as the main deadzone (it's a mirror, not a second deadzone). | Yes |
| 027_left_stick_adv_deadzone2_back_to_10.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 10. Back to baseline. | Yes |
| 028_left_stick_adv_output_right_stick.pcapng | 2026-12-18 | usbmon3 | 3.5 | Advanced: Output toggle left stick → right stick. | Yes |
| 029_left_stick_adv_output_direction_buttons.pcapng | 2026-12-18 | usbmon3 | 3.5 | Output → direction buttons (no key set chosen). | Yes |
| 030_left_stick_adv_output_dirbuttons_dpad.pcapng | 2026-12-18 | usbmon3 | 3.5 | Direction buttons: D-pad chosen. | Yes |
| 031_left_stick_adv_output_dirbuttons_wasd.pcapng | 2026-12-18 | usbmon3 | 3.5 | Direction buttons: WASD chosen (centre = LShift). | Yes |
| 032_left_stick_adv_output_mouse.pcapng | 2026-12-18 | usbmon3 | 3.5 | Output → mouse (DPI shows 50). | Yes |
| 033_left_stick_adv_output_mouse_dpi.pcapng | 2026-12-18 | usbmon3 | 3.5 | Mouse DPI 50 → 80 (via 69, 77, 79). | Yes |
| 034_left_stick_adv_output_mouse_dpi_back_to_50.pcapng | 2026-12-18 | usbmon3 | 3.5 | DPI 80 → 50. | Yes |
| 035_left_stick_adv_output_back_to_left_stick.pcapng | 2026-12-18 | usbmon3 | 3.5 | Output → left stick. Bytes 577–581 still hold WASD/LShift from 031 (ignored in stick mode; baseline had 00s). | Yes |
| 036_right_stick_deadzone_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Right Stick Deadzone Initial 10 → 20. Wrote offset 585 = 553 + 32, as predicted. | Yes |
| 037_right_stick_deadzone_initial_back_to_10.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 10. Back to baseline. | Yes |
| 038_left_trigger_deadzone_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left Trigger Deadzone Initial 5 → 20 (offset 497, as predicted). **Side effect:** ~10 s later Owen opened the Right Trigger tab, and the app rewrote RT curve points (542–547) by itself. | Yes for LT; RT write is the app tidying up |
| 039_left_trigger_deadzone_initial_back_to_5.pcapng | 2026-12-18 | usbmon3 | 3.5 | Same slider 20 → 5 (several releases). | Yes |
| 040_left_trigger_hair_adaptive.pcapng | 2026-12-18 | usbmon3 | 3.5 | LT Hair Trigger Mode Off → Adaptive (an initial/max slider appears, 10/90). | Yes |
| 041_left_trigger_hair_fixed.pcapng | 2026-12-18 | usbmon3 | 3.5 | Adaptive → Fixed. | Yes |
| 042_left_trigger_hair_fixed_initial.pcapng | 2026-12-18 | usbmon3 | 3.5 | Hair trigger Initial 10 → 20 (via 19). | Yes |
| 043_left_trigger_hair_fixed_initial_back_to_10.pcapng | 2026-12-18 | usbmon3 | 3.5 | Hair trigger Initial 20 → 10. | Yes |
| 044_left_trigger_hair_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Fixed → Off. LT back to baseline. | Yes |
| 045_report_rate_500.pcapng | 2026-12-18 | usbmon3 | 3.5 | Home screen: Report Rate 1000 → 500 Hz. State stream drops from 1000/s to 500/s at the moment of the write. Also `0F 0D 01 01` on opening the home screen. | Yes |
| 046_report_rate_250.pcapng | 2026-12-18 | usbmon3 | 3.5 | 500 → 250 Hz. Stream drops to 250/s. | Yes |
| 047_report_rate_back_to_1000.pcapng | 2026-12-18 | usbmon3 | 3.5 | 250 → 1000 Hz. Stream back to 1000/s. Back to baseline. | Yes |
| 048_vibration_left_grip.pcapng | 2026-12-18 | usbmon3 | 3.5 | Vibrations: Left Grip level 3 → 2. | Yes |
| 049_vibration_left_grip_range_then_back_to_3.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left Grip → max (4) → min (0) → back to 3, with some in-between values. Ends at baseline. | Yes |
| 050_button_L4_map_to_A.pcapng | 2026-12-18 | usbmon3 | 3.5 | Buttons: L4 picker LB → A (179 = 09), then A clicked again, which unmapped it (178–179 = 00 00). Owen re-mapped to A outside the capture. | Yes (two steps, both noted) |
| 051_button_L4_map_back_to_LB.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 picker → LB (179 = 05). Back to baseline. | Yes |
| 052_button_L4_cycle_all_targets.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 mapped to every picker target in reading order (A B X Y, ▲▼◀▶, LB RB LT RT, LS RS View Menu, Share Mic Swap), then back to LB. One setting, many values: gives the full button code table. | Yes |
| 053_button_L4_turbo.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 picker → Advanced Settings: Turbo Off → 15 Hz (via 14). | Yes |
| 054_button_L4_turbo_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Turbo → Off. | Yes |
| 055_button_L4_continuous_on.pcapng | 2026-12-18 | usbmon3 | 3.5 | Continuous trigger off → on. | Yes |
| 056_button_L4_continuous_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Continuous trigger on → off. | Yes |
| 057_button_L4_multi_toggle_on.pcapng | 2026-12-18 | usbmon3 | 3.5 | "Map multiple buttons" toggle on. **Nothing sent** (app-only switch). | Yes |
| 058_button_L4_multi_add_RB.pcapng | 2026-12-18 | usbmon3 | 3.5 | Multiple buttons: added RB (L4 = LB + RB). | Yes |
| 059_button_L4_multi_remove_RB.pcapng | 2026-12-18 | usbmon3 | 3.5 | RB removed, toggle off. Back to baseline. | Yes |
| 060_button_A_map_to_B.pcapng | 2026-12-18 | usbmon3 | 3.5 | Buttons: A → B. Wrote 122–123 = 01 0A, as predicted from slot = 64 + (code−1)×7. | Yes |
| 061_button_A_unmap.pcapng | 2026-12-18 | usbmon3 | 3.5 | A: B clicked again → unmapped (122–123 = 00 00). Back to baseline. | Yes |
| 062_button_R4_map_to_A.pcapng | 2026-12-18 | usbmon3 | 3.5 | R4 → A. Wrote 338 = 09 (337 was already 01: baseline R4 = "remapped to itself", code 0x12). | Yes |
| 063_button_R4_unmap.pcapng | 2026-12-18 | usbmon3 | 3.5 | R4: A clicked again → unmapped (337–338 = 00 00). Baseline was 01 12; same behaviour. | Yes |
| 064_shift_layer_switch_view.pcapng | 2026-12-18 | usbmon3 | 3.5 | "Switch to Shift Layer" clicked (view only): app sent `0F 07 05` (activate record 5). | Yes |
| 065a_shift_layer_clicking_around.pcapng | 2026-12-18 | usbmon3 | 3.5 | Owen navigating in the shift layer before the next step: only `0F 0D 01 01` and `0F 07 05`. | Navigation only |
| 065_shift_layer_switch_back.pcapng | 2026-12-18 | usbmon3 | 3.5 | Left the shift layer, home screen shows Profile 2: app sent `0F 07 02`. | Yes |
| 066_button_R4_map_to_shift.pcapng | 2026-12-18 | usbmon3 | 3.5 | Normal layer: R4 → ⇄ Shift. Wrote R4 slot 337–338 = 01 E7. No other bytes. | Yes |
| 067_shift_layer_A_map_to_B.pcapng | 2026-12-18 | usbmon3 | 3.5 | Shift layer: A → B. App sent `0F 07 05`, then wrote **record 5** offset 122 = 01 0A, then `0F 07 02` on leaving. | Yes |
| 068_shift_layer_A_unmap.pcapng | 2026-12-18 | usbmon3 | 3.5 | Shift layer: A unmapped (record 5 offset 122 = 00 00), with `0F 07 05` / `0F 07 02` around it. | Yes |
| 069_button_R4_unmap_shift.pcapng | 2026-12-18 | usbmon3 | 3.5 | Normal layer: R4 Shift removed (337–338 = 00 00). | Yes |
| 070_button_L4_mouse_targets_sweep.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → Advanced → Mouse: clicked Left, Middle, Right, MB4, MB5, Scroll Up, Scroll Down in order (one accidental trip into the shift layer: `0F 07 05`/`0F 07 02` only). | Yes |
| 071_button_L4_keyboard_sample.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → Advanced → Keyboard: Esc, F1, `, 1, Backspace, Tab, Q, Caps, Enter, Z, RShift, Space. All 12 matched the row-by-row prediction. | Yes |
| 072_button_L4_back_to_LB.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → LB. Back to baseline. | Yes |
| 073_button_L4_numpad_sample.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → Numeric Keypad: Num Lock, 7, 4, 1, 0, Enter. | Yes |
| 074_button_L4_numpad_sample2.pcapng | 2026-12-18 | usbmon3 | 3.5 | Numeric Keypad: / * − + . Insert Home PgUp Delete End PgDn ↑ ← ↓ → VolDown Mute VolUp Play Stop Prev Next (in that order). | Yes |
| 075_button_L4_back_to_LB_2.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → LB after the numpad sweep. Back to baseline. | Yes |
| 076_macro_tab_view.pcapng | 2026-12-18 | usbmon3 | 3.5 | Opened L4 → Advanced → Macro tab (screenshot 16). Nothing sent. | Yes |
| 077_macro_L4_single_action_A.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 macro: + one action (A, interval 0, duration 100), Confirm. One write at Confirm; it also cleared L4's LB remap (178–179 = 00 00). | Yes |
| 078_macro_L4_duration_250.pcapng | 2026-12-18 | usbmon3 | 3.5 | Macro action 1 duration 100 → 250, Confirm. | Yes |
| 079_macro_L4_add_second_action_B.pcapng | 2026-12-18 | usbmon3 | 3.5 | Macro: + second action B (defaults; interval between A and B shows 100), Confirm (screenshot 18). | Yes |
| 080_macro_L4_long_press.pcapng | 2026-12-18 | usbmon3 | 3.5 | Macro trigger Single Press → Long Press, Confirm (183: 01 → 03). | Yes |
| 081_macro_L4_loop_on.pcapng | 2026-12-18 | usbmon3 | 3.5 | Macro Loop on, Confirm (183: 03 → 07). No extra loop setting in the app. | Yes |
| 082_macro_L4_clear_all.pcapng | 2026-12-18 | usbmon3 | 3.5 | Macro: Clear All (183 = 06, loop/count/steps zeroed), Loop off (183 = 02), Single Press (183 = 00), Confirm. Macro area back to baseline zeros. | Yes |
| 083_button_L4_back_to_LB_3.pcapng | 2026-12-18 | usbmon3 | 3.5 | L4 → LB (178–179 = 01 05). Back to baseline. | Yes |
| 084_motion_aim_activate_method.pcapng | 2026-12-18 | usbmon3 | 3.5 | Motion → Aim: Activate Method Off → Hold to turn on (614 = 01). Picker opened by mistake first; it sent nothing. | Yes |
| 085_motion_aim_activate_button.pcapng | 2026-12-18 | usbmon3 | 3.5 | Activate Button → LT (615 = 0x13). | Yes |
| 086_motion_aim_xaxis_mode.pcapng | 2026-12-18 | usbmon3 | 3.5 | X-Axis Output Mode clicked twice by Owen (to check the labels). Only `616 = 02` seen (yaw). | Ambiguous: superseded by 087–089 |
| 087_motion_aim_xaxis_mode_back.pcapng | 2026-12-18 | usbmon3 | 3.5 | X-Axis mode → roll (616 = 01). | Yes |
| 088_motion_aim_xaxis_mode_to_yaw.pcapng | 2026-12-18 | usbmon3 | 3.5 | X-Axis mode → yaw + roll (616 = 03). | Yes |
| 089_motion_aim_xaxis_mode_to_yaw_2.pcapng | 2026-12-18 | usbmon3 | 3.5 | X-Axis mode → yaw (616 = 02). Back to baseline. | Yes |
| 090_motion_aim_output.pcapng | 2026-12-18 | usbmon3 | 3.5 | Aim Output: left stick → right stick (640 = 02). | Yes |
| 091_motion_aim_output_back_to_left.pcapng | 2026-12-18 | usbmon3 | 3.5 | Output cycled: D-pad (03) → mouse (04) → left stick (01). Back to baseline. | Yes |
| 092_motion_aim_activate_method_cycle_to_off.pcapng | 2026-12-18 | usbmon3 | 3.5 | Activate Method cycled twice: press to switch 02, always on 03, off 00, hold 01, … ends off (00). | Yes |
| 093_motion_aim_activate_button_clear.pcapng | 2026-12-18 | usbmon3 | 3.5 | Output cycled once more by accident (02, 03, 04, 01; ends left stick), then Activate Button → none (615 = FF; baseline was 00). | Yes (output ends at baseline) |
| 094_motion_tilt_activate_method.pcapng | 2026-12-18 | usbmon3 | 3.5 | Motion → Tilt tab: app tidied Tilt curve points on view (660–665: 2B 40 71 80 B8 BF → 28 29 80 80 D7 D6). Then Activate Method hold 01 → 02 → 03 → off 00 at offset 647. | Yes (curve write = app tidy-up) |
| 095_lights_open_tab.pcapng | 2026-12-18 | usbmon3 | 3.5 | Opened Lights page, no change. Only `0F 0D 01 01` (no re-read; record 0x20 was read at connect). | Yes |
| 096_lights_brightness.pcapng | 2026-12-18 | usbmon3 | 3.5 | Lights brightness 0 → 50. Record 0x20 offset 4 = 0x32. (Pad lights were asleep, so no visible change.) | Yes |
| 097_lights_speed.pcapng | 2026-12-18 | usbmon3 | 3.5 | Lights speed 1 → 10. Offset 3: 0x13 → 0x0A (stored = 20 − shown). | Yes |
| 098_lights_speed_to_5.pcapng | 2026-12-18 | usbmon3 | 3.5 | Lights speed 10 → 5. Offset 3 = 0x0F. Confirms 20 − shown. | Yes |
| 099_lights_preset_change.pcapng | 2026-12-18 | usbmon3 | 3.5 | Slot I: no preset highlighted → Flow. App wrote offsets 1–79 (whole slot body: effect 05, 05, speed 03, brightness kept 0x32, colours). | Yes |
| 100_lights_slot_I_to_II.pcapng | 2026-12-18 | usbmon3 | 3.5 | Active animation slot I → II. Offset 0: 00 → 01. Pad lights changed. | Yes |
| 101_lights_led_colour.pcapng | 2026-12-18 | usbmon3 | 3.5 | **Several changes, separable by time.** 52 s: slot II KF1 LED 1 → white (offset 129 = FF FF FF). 83 s: Off preset (slot II header 01 05 0A 64 + 75 zero bytes). 86 s: Flow preset again. 94 s: LED 1 → white again. | Yes (each change at its own time and offset) |
| 102_lights_led2_colour.pcapng | 2026-12-18 | usbmon3 | 3.5 | Slot II KF1 LED 2 → white: offset 139–140 = FF FF (138 already FF). | Yes |
| 103_lights_led3_colour.pcapng | 2026-12-18 | usbmon3 | 3.5 | Slot II KF1 LED 3 (yellow) → white: offset 134 = FF. | Yes |
| 104_lights_led4_colour.pcapng | 2026-12-18 | usbmon3 | 3.5 | Slot II KF1 LED 4 (red) → white: offset 142–143 = FF FF. | Yes |
| 105_lights_remove_keyframe.pcapng | 2026-12-18 | usbmon3 | 3.5 | 5 s: accidental LED 4 tweak (142–143 = EB EB). 10 s: removed keyframe 5: slot II +0 (offset 125) 05 → 04. | Yes (two changes, separate times/offsets) |
| 106_lights_pick_up_to_wake.pcapng | 2026-12-18 | usbmon3 | 3.5 | Pick up to wake on → off: offset 626 = 00. | Yes |
| 107_lights_sleep_timer.pcapng | 2026-12-18 | usbmon3 | 3.5 | Sleep when inactive 10 → 20 min: offset 627 = 0x14. | Yes |
| 108_lights_audio_reactive.pcapng | 2026-12-18 | usbmon3 | 3.5 | Audio reactive off → on: offset 621 = 01. | Yes |
| 109_profile_2_to_3.pcapng | 2026-12-18 | usbmon3 | 3.5 | Profile 2 → 3: `0F 07 03`. Then the app filled in the never-opened profile 3 with its defaults (offsets 65–673: curve points, outputs, trigger blocks, turbo Hz 10 → 0). | Yes |
| 110_profile_3_to_2.pcapng | 2026-12-18 | usbmon3 | 3.5 | Profile 3 → 2: `0F 07 02` only. | Yes |
| 111_reset_to_default.pcapng | 2026-12-18 | usbmon3 | 3.5 | Reset to default (asks "reset this profile"). 25.9 s: Tilt block tidy write at 648 (app view-write). 27.4 s: app writes defaults to profile 2 offsets 34–675 and lights record 125–627. No dedicated reset command. | Yes |
| 112_dongle_xinput_app_connect.pcapng | 2026-12-19 | usbmon1 | 1.8 (dongle 3537:100B) | Pad on the 2.4 GHz dongle in XInput mode (green; Menu + Share once from PS4/blue). Dongle redirected to the VM; GameSir Connect recognised the pad. Same commands as wired (0F 09, 0F 0B, 72 × 0F 04 reads, 0F 0D); all records read identical to the wired read. No extra framing. | Yes |
| 113_lights_preset_rainbow.pcapng | 2026-12-19 | usbmon1 | 1.17 (dongle) | Slot I: Rainbow preset at 7.4 s (8 keyframes, speed 10). Separately at 13.4 s: brightness 0 → 51 (offset 4 = 0x33). | Yes (two changes, separable by time and offset) |
| 114_lights_preset_pulse.pcapng | 2026-12-19 | usbmon1 | 1.17 (dongle) | Pulse preset at 19.4 s (2 keyframes, speed 5). Earlier: L4 pressed on the pad and the Lights tab clicked, which sent unknown `0F 0D 01 01` ×3 (5.4 s, 13.0 s). | Preset only |
| 115_lights_preset_standoff.pcapng | 2026-12-19 | usbmon1 | 1.17 (dongle) | Standoff preset (1 keyframe, speed 10). | Yes |
| 116_lights_preset_alarm.pcapng | 2026-12-19 | usbmon1 | 1.17 (dongle) | Alarm preset (6 keyframes, speed 18). | Yes |
| 117_vibration_right.pcapng | 2026-12-19 | usbmon1 | 1.17 (dongle) | Right grip vibration level 3 → 2: offset 33 = 0x32. The pad dropped off the dongle ~10 s later (end of capture). | Yes |
| 118_lt_deadzone_max.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | LT deadzone max 95 → 80: offset 498 (plus recomputed curve points). | Yes |
| 119_lt_hair_trigger_max.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | LT hair trigger switched on (506 = 0x81, adaptive) at 66.9 s, then max 90 → 70 at 71–73.5 s: offset 508. Separable. | Yes |
| 120_lt_curve_preset.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | LT curve linear → concave/convex: 510 = 01, 511 = 64, points. | Yes |
| 121_lt_anti_deadzone.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | LT anti-deadzone initial 0 → 10: offset 499. | Yes |
| 122_lt_anti_deadzone_max.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | LT anti-deadzone max 100 → 80: offset 500. | Yes |
| 123_aim_deadzone.pcapng | 2026-12-19 | usbmon1 | 1.19 (dongle) | Aim deadzone initial 10 → 20: offset 618 (plus recomputed curve points). | Yes |
| 124_fw356_connect.pcapng | 2026-12-19 | usbmon3 | 17 (wired) | **Firmware 3.5.6** (after updating from 3.2.6 through GameSir Connect): app connecting, no changes. Same commands and counts as capture 000; all six records byte-for-byte identical to the pre-update backup; input stream layout unchanged. The update itself was **not** captured. | Yes |
| 125_gsc_start_usb.pcapng (+ net/125_gsc_start_network.pcapng) | 2026-12-19 | usbmon3 + vnet1 | 3.5.6 | GameSir Connect started with the pad attached. Network: one HTTPS connection to pc-connect-update.gamesir-cdn.com (~7 KB back), made at startup before the pad's firmware was read. Network capture kept local (VM traffic), not for publishing. | USB yes |
| 126_onpad_profile_switch_up.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | M + right stick up once: profile 1 → 4. Pad sends `10 0F 30 00 00 00 01`, app asks `0F 0B`, then fills blank profile 4 with defaults. | Yes |
| 127_onpad_profile_4_to_next.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Several single steps: 4 → 3 → 2 → 1 → 4 (up), then 4 → 1 (down). Same announcement every step; two small curve-point tidy writes. | Yes |
\n| 128_onpad_hair_trigger_lt_on.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Hold M + LT 2 s, twice (on, then off). Pad sends `10 0F 01 01 FA 00 03`; app reads it with `0F 10` → `10 11 … 81 0A 5A`, then `… 01 0A 5A`; app writes 506 = 00. Ended as it started. | Yes |
| 129_onpad_vibration_down_up.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | M + D-pad down (registered twice: 50 → 25 → 0 %), then up (→ 25 %). Pad sends `10 0F 01 00 20 00 04`; app reads offsets 32–35. | Yes |
| 130_onpad_vibration_restore_up.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | M + D-pad up once: 25 → 50 % (back to start). | Yes |
| 131_onpad_light_slot_next_back.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Busy one: Share pressed several times (keyboard report Win+Alt+PrtScn), pad unplugged/replugged (~44 s, app re-read everything), then M + left stick right/left: `10 0F 20 00 00 00 01`, slot 0 → 1 → 0. | Yes (light part at 114–122 s) |
| 132_onpad_zero_deadzone_ls_on_off.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Hold M + LS twice: left stick 550–556 → Raw + deadzone 0, then Circle + 10. | Yes |
| 133_onpad_abxy_swap_on_off.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Hold M + A twice: offset 44 → 1 → 0 (A/B X/Y swap). | Yes |
| 134_onpad_turbo_a_then_clear.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | M + A once (turbo A: 120–121 = 01 0A), double-click M (8 notes: A B X Y LB RB LT RT turbo → 00 00). | Yes |
| 135_lt_remap_to_a.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | Buttons page: LT mapped to A. One write: profile 1 offset 501 = `01 09`. | Yes |
| 136_lt_remap_back_to_lt.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | LT mapped back to LT: offset 501 = `00 00`. | Yes |
| 137_mode_switch_to_ps4_gsc_open.pcapng | 2026-12-19 | usbmon3 | 3.5.6 | GameSir Connect open, Owen cycled modes with View + Menu (ended back in XInput). Large (100 MB), mixed; not decoded. Owen confirmed GameSir Connect only works with the pad in XInput mode. | No |
| 138_dongle_gsc_connect_channel41.pcapng | 2026-12-19 | usbmon1 | 3.5.6 / dongle 1.1.6 | Dongle (3537:100B, pad connected) redirected to the VM with GameSir Connect open. Normal connect (`0F 09` → "0356" + "0116", `0F 0B`, `0F 0D`, reads). No report 0x41 traffic. | Yes |
| 139_dongle_fw121_connect.pcapng | 2026-12-19 | usbmon1 | 3.5.6 / dongle 1.2.1 | After Owen updated the dongle (not captured): GameSir Connect restarted. Firmware answer "0356" + "0121"; all records identical to 138. | Yes |
| 140_dongle_idle_channel41.pcapng | 2026-12-19 | usbmon1 | dongle 1.2.1 | Pad off → dongle idle (0575), redirected to VM: GameSir Connect sent nothing. Pair button → dongle re-enumerated (left the VM). Pairing with Home + Share: no USB traffic. No report 0x41 at all. | Yes |
| 141_stick_trigger_calibration.pcapng | 2026-12-21 | usbmon3 | 3.5.6 | Wired, no GameSir Connect: Owen did the stick and trigger calibration with the buttons (View + Menu + Home, A, full range, A). The input stream runs throughout. Buttons held from 34.83 s, readings re-centred at 36.82 s, A at 61.92 s and 100.84 s. Settings identical before and after. | Yes |
