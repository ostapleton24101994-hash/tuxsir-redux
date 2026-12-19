//! Button / key codes used by remaps, direction keys, macros and motion
//! activation. See PROTOCOL.md "Key codes".

/// (code, name). Names are what users type in TOML files and on the command line.
const KEYS: &[(u8, &str)] = &[
    (0x00, "unset"),
    // Gamepad (capture 052). 13 = home and 17 = l4 are inferred from the gaps.
    (1, "up"), (2, "down"), (3, "left"), (4, "right"),
    (5, "lb"), (6, "rb"), (7, "l3"), (8, "r3"),
    (9, "a"), (10, "b"), (11, "x"), (12, "y"),
    (13, "home"), (14, "view"), (15, "menu"), (16, "share"),
    (17, "l4"), (18, "r4"), (19, "lt"), (20, "rt"),
    (230, "mic"), (231, "shift"), (255, "none"),
    // Keyboard, row by row from Esc = 50 (captures 031, 071).
    (50, "key_esc"), (51, "key_f1"), (52, "key_f2"), (53, "key_f3"), (54, "key_f4"),
    (55, "key_f5"), (56, "key_f6"), (57, "key_f7"), (58, "key_f8"), (59, "key_f9"),
    (60, "key_f10"), (61, "key_f11"), (62, "key_f12"),
    (63, "key_grave"), (64, "key_1"), (65, "key_2"), (66, "key_3"), (67, "key_4"),
    (68, "key_5"), (69, "key_6"), (70, "key_7"), (71, "key_8"), (72, "key_9"),
    (73, "key_0"), (74, "key_minus"), (75, "key_equal"), (76, "key_backspace"),
    (77, "key_tab"), (78, "key_q"), (79, "key_w"), (80, "key_e"), (81, "key_r"),
    (82, "key_t"), (83, "key_y"), (84, "key_u"), (85, "key_i"), (86, "key_o"),
    (87, "key_p"), (88, "key_lbracket"), (89, "key_rbracket"), (90, "key_backslash"),
    (91, "key_capslock"), (92, "key_a"), (93, "key_s"), (94, "key_d"), (95, "key_f"),
    (96, "key_g"), (97, "key_h"), (98, "key_j"), (99, "key_k"), (100, "key_l"),
    (101, "key_semicolon"), (102, "key_apostrophe"), (103, "key_enter"),
    (104, "key_lshift"), (105, "key_z"), (106, "key_x"), (107, "key_c"), (108, "key_v"),
    (109, "key_b"), (110, "key_n"), (111, "key_m"), (112, "key_comma"), (113, "key_dot"),
    (114, "key_slash"), (115, "key_rshift"),
    (116, "key_lctrl"), (117, "key_super"), (118, "key_lalt"), (119, "key_space"),
    (120, "key_ralt"), (121, "key_rctrl"),
    // Numeric keypad tab (captures 073-074).
    (122, "key_insert"), (123, "key_home"), (124, "key_pageup"), (125, "key_delete"),
    (126, "key_end"), (127, "key_pagedown"), (128, "key_up"), (129, "key_down"),
    (130, "key_left"), (131, "key_right"), (132, "key_numlock"),
    (133, "kp_slash"), (134, "kp_asterisk"), (135, "kp_minus"), (136, "kp_plus"),
    (137, "kp_dot"), (138, "kp_enter"),
    (139, "kp_0"), (140, "kp_1"), (141, "kp_2"), (142, "kp_3"), (143, "kp_4"),
    (144, "kp_5"), (145, "kp_6"), (146, "kp_7"), (147, "kp_8"), (148, "kp_9"),
    (149, "media_playpause"), (150, "media_stop"), (151, "media_next"), (152, "media_prev"),
    (153, "volume_up"), (154, "volume_down"), (155, "volume_mute"),
    // Mouse (capture 070). 203/204 order of buttons 4/5 still to recheck.
    (200, "mouse_left"), (201, "mouse_middle"), (202, "mouse_right"),
    (203, "mouse_5"), (204, "mouse_4"), (205, "scroll_up"), (206, "scroll_down"),
];

/// Name for a code; unknown codes come out as `0xNN` so nothing is lost.
pub fn name(code: u8) -> String {
    KEYS.iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| format!("0x{code:02x}"))
}

/// Code for a name (case-insensitive), or a raw `0xNN` value.
pub fn code(name: &str) -> Option<u8> {
    let n = name.trim().to_ascii_lowercase();
    if let Some(hex) = n.strip_prefix("0x") {
        return u8::from_str_radix(hex, 16).ok();
    }
    KEYS.iter().find(|(_, k)| *k == n).map(|(c, _)| *c)
}

/// All known names, for help text and shell completion.
pub fn all_names() -> impl Iterator<Item = &'static str> {
    KEYS.iter().map(|(_, n)| *n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_round_trip() {
        for (c, n) in KEYS {
            assert_eq!(code(n), Some(*c), "{n}");
            assert_eq!(KEYS.iter().filter(|(_, m)| m == n).count(), 1, "{n}");
            assert_eq!(KEYS.iter().filter(|(d, _)| d == c).count(), 1, "{c}");
        }
        assert_eq!(name(0x2a), "0x2a"); // 42: not a known code
        assert_eq!(code("0x2a"), Some(0x2a));
        assert_eq!(code("A"), Some(9));
    }
}
