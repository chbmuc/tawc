//! Android `KeyEvent.KEYCODE_*` → Linux evdev keycode mapping.
//!
//! `nativeSendKeyEvent` from Kotlin hands us Android KeyEvent codes;
//! `KeyboardHandle::input` wants evdev keycodes (event_loop offsets by +8
//! to land in XKB space). All translation lives here so the JNI entry
//! point stays a thin shim.
//!
//! The numeric codes on both sides come from:
//! - Android: `frameworks/base/core/java/android/view/KeyEvent.java`
//! - Linux:   `/usr/include/linux/input-event-codes.h`

/// evdev `KEY_ENTER`. Re-exposed because `nativeCommitText` converts a
/// literal `"\n"` from the IME into an Enter key event.
pub const EVDEV_KEY_ENTER: u32 = 28;
pub const EVDEV_KEY_ESC: u32 = 1;
/// evdev `KEY_BACK` (keysym `XF86Back`): what Android Back sends to apps.
pub const EVDEV_KEY_BACK: u32 = 158;

/// Translate an Android `KeyEvent.KEYCODE_*` value into the matching
/// Linux evdev keycode. `None` for keys we have no mapping for (media
/// keys, gamepad buttons, Android-specific keys like BACK/HOME/MENU,
/// etc.) — caller logs and drops.
pub fn android_to_evdev(android: i32) -> Option<u32> {
    Some(match android {
        // Editing
        67 => 14,                  // KEYCODE_DEL            -> KEY_BACKSPACE
        112 => 111,                // KEYCODE_FORWARD_DEL    -> KEY_DELETE
        66 => EVDEV_KEY_ENTER,     // KEYCODE_ENTER          -> KEY_ENTER
        61 => 15,                  // KEYCODE_TAB            -> KEY_TAB
        111 => EVDEV_KEY_ESC,      // KEYCODE_ESCAPE         -> KEY_ESC
        62 => 57,                  // KEYCODE_SPACE          -> KEY_SPACE

        // Navigation
        19 => 103,                 // KEYCODE_DPAD_UP        -> KEY_UP
        20 => 108,                 // KEYCODE_DPAD_DOWN      -> KEY_DOWN
        21 => 105,                 // KEYCODE_DPAD_LEFT      -> KEY_LEFT
        22 => 106,                 // KEYCODE_DPAD_RIGHT     -> KEY_RIGHT
        122 => 102,                // KEYCODE_MOVE_HOME      -> KEY_HOME
        123 => 107,                // KEYCODE_MOVE_END       -> KEY_END
        92 => 104,                 // KEYCODE_PAGE_UP        -> KEY_PAGEUP
        93 => 109,                 // KEYCODE_PAGE_DOWN      -> KEY_PAGEDOWN
        124 => 110,                // KEYCODE_INSERT         -> KEY_INSERT

        // Modifiers / locks / system
        59 => 42,                  // KEYCODE_SHIFT_LEFT     -> KEY_LEFTSHIFT
        60 => 54,                  // KEYCODE_SHIFT_RIGHT    -> KEY_RIGHTSHIFT
        113 => 29,                 // KEYCODE_CTRL_LEFT      -> KEY_LEFTCTRL
        114 => 97,                 // KEYCODE_CTRL_RIGHT     -> KEY_RIGHTCTRL
        57 => 56,                  // KEYCODE_ALT_LEFT       -> KEY_LEFTALT
        58 => 100,                 // KEYCODE_ALT_RIGHT      -> KEY_RIGHTALT
        117 => 125,                // KEYCODE_META_LEFT      -> KEY_LEFTMETA
        118 => 126,                // KEYCODE_META_RIGHT     -> KEY_RIGHTMETA
        115 => 58,                 // KEYCODE_CAPS_LOCK      -> KEY_CAPSLOCK
        143 => 69,                 // KEYCODE_NUM_LOCK       -> KEY_NUMLOCK
        116 => 70,                 // KEYCODE_SCROLL_LOCK    -> KEY_SCROLLLOCK
        121 => 119,                // KEYCODE_BREAK          -> KEY_PAUSE
        120 => 99,                 // KEYCODE_SYSRQ          -> KEY_SYSRQ

        // Function keys
        131 => 59,                 // KEYCODE_F1             -> KEY_F1
        132 => 60,                 // KEYCODE_F2             -> KEY_F2
        133 => 61,                 // KEYCODE_F3             -> KEY_F3
        134 => 62,                 // KEYCODE_F4             -> KEY_F4
        135 => 63,                 // KEYCODE_F5             -> KEY_F5
        136 => 64,                 // KEYCODE_F6             -> KEY_F6
        137 => 65,                 // KEYCODE_F7             -> KEY_F7
        138 => 66,                 // KEYCODE_F8             -> KEY_F8
        139 => 67,                 // KEYCODE_F9             -> KEY_F9
        140 => 68,                 // KEYCODE_F10            -> KEY_F10
        141 => 87,                 // KEYCODE_F11            -> KEY_F11
        142 => 88,                 // KEYCODE_F12            -> KEY_F12

        // Letters
        29 => 30,                  // KEYCODE_A              -> KEY_A
        30 => 48,                  // KEYCODE_B              -> KEY_B
        31 => 46,                  // KEYCODE_C              -> KEY_C
        32 => 32,                  // KEYCODE_D              -> KEY_D
        33 => 18,                  // KEYCODE_E              -> KEY_E
        34 => 33,                  // KEYCODE_F              -> KEY_F
        35 => 34,                  // KEYCODE_G              -> KEY_G
        36 => 35,                  // KEYCODE_H              -> KEY_H
        37 => 23,                  // KEYCODE_I              -> KEY_I
        38 => 36,                  // KEYCODE_J              -> KEY_J
        39 => 37,                  // KEYCODE_K              -> KEY_K
        40 => 38,                  // KEYCODE_L              -> KEY_L
        41 => 50,                  // KEYCODE_M              -> KEY_M
        42 => 49,                  // KEYCODE_N              -> KEY_N
        43 => 24,                  // KEYCODE_O              -> KEY_O
        44 => 25,                  // KEYCODE_P              -> KEY_P
        45 => 16,                  // KEYCODE_Q              -> KEY_Q
        46 => 19,                  // KEYCODE_R              -> KEY_R
        47 => 31,                  // KEYCODE_S              -> KEY_S
        48 => 20,                  // KEYCODE_T              -> KEY_T
        49 => 22,                  // KEYCODE_U              -> KEY_U
        50 => 47,                  // KEYCODE_V              -> KEY_V
        51 => 17,                  // KEYCODE_W              -> KEY_W
        52 => 45,                  // KEYCODE_X              -> KEY_X
        53 => 21,                  // KEYCODE_Y              -> KEY_Y
        54 => 44,                  // KEYCODE_Z              -> KEY_Z

        // Top-row digits (Android KEYCODE_0 = 7; evdev KEY_0 = 11, KEY_1..9 = 2..10)
        7 => 11,                   // KEYCODE_0              -> KEY_0
        8 => 2,                    // KEYCODE_1              -> KEY_1
        9 => 3,                    // KEYCODE_2              -> KEY_2
        10 => 4,                   // KEYCODE_3              -> KEY_3
        11 => 5,                   // KEYCODE_4              -> KEY_4
        12 => 6,                   // KEYCODE_5              -> KEY_5
        13 => 7,                   // KEYCODE_6              -> KEY_6
        14 => 8,                   // KEYCODE_7              -> KEY_7
        15 => 9,                   // KEYCODE_8              -> KEY_8
        16 => 10,                  // KEYCODE_9              -> KEY_9

        // Punctuation
        68 => 41,                  // KEYCODE_GRAVE          -> KEY_GRAVE
        69 => 12,                  // KEYCODE_MINUS          -> KEY_MINUS
        70 => 13,                  // KEYCODE_EQUALS         -> KEY_EQUAL
        71 => 26,                  // KEYCODE_LEFT_BRACKET   -> KEY_LEFTBRACE
        72 => 27,                  // KEYCODE_RIGHT_BRACKET  -> KEY_RIGHTBRACE
        73 => 43,                  // KEYCODE_BACKSLASH      -> KEY_BACKSLASH
        74 => 39,                  // KEYCODE_SEMICOLON      -> KEY_SEMICOLON
        75 => 40,                  // KEYCODE_APOSTROPHE     -> KEY_APOSTROPHE
        76 => 53,                  // KEYCODE_SLASH          -> KEY_SLASH
        55 => 51,                  // KEYCODE_COMMA          -> KEY_COMMA
        56 => 52,                  // KEYCODE_PERIOD         -> KEY_DOT
        // Android layouts remap physical keys to these (German's `<>|` is
        // PLUS, UK's `#~` is POUND). Each Android keycode needs its own
        // evdev code, since the keymap gives every key its characters
        // ([`xkb_keymap`]); KEY_RO is otherwise unused.
        81 => 86,                  // KEYCODE_PLUS           -> KEY_102ND
        18 => 89,                  // KEYCODE_POUND          -> KEY_RO

        // Numpad
        144 => 82,                 // KEYCODE_NUMPAD_0       -> KEY_KP0
        145 => 79,                 // KEYCODE_NUMPAD_1       -> KEY_KP1
        146 => 80,                 // KEYCODE_NUMPAD_2       -> KEY_KP2
        147 => 81,                 // KEYCODE_NUMPAD_3       -> KEY_KP3
        148 => 75,                 // KEYCODE_NUMPAD_4       -> KEY_KP4
        149 => 76,                 // KEYCODE_NUMPAD_5       -> KEY_KP5
        150 => 77,                 // KEYCODE_NUMPAD_6       -> KEY_KP6
        151 => 71,                 // KEYCODE_NUMPAD_7       -> KEY_KP7
        152 => 72,                 // KEYCODE_NUMPAD_8       -> KEY_KP8
        153 => 73,                 // KEYCODE_NUMPAD_9       -> KEY_KP9
        154 => 98,                 // KEYCODE_NUMPAD_DIVIDE  -> KEY_KPSLASH
        155 => 55,                 // KEYCODE_NUMPAD_MULTIPLY-> KEY_KPASTERISK
        156 => 74,                 // KEYCODE_NUMPAD_SUBTRACT-> KEY_KPMINUS
        157 => 78,                 // KEYCODE_NUMPAD_ADD     -> KEY_KPPLUS
        158 => 83,                 // KEYCODE_NUMPAD_DOT     -> KEY_KPDOT
        159 => 121,                // KEYCODE_NUMPAD_COMMA   -> KEY_KPCOMMA
        160 => 96,                 // KEYCODE_NUMPAD_ENTER   -> KEY_KPENTER
        161 => 117,                // KEYCODE_NUMPAD_EQUALS  -> KEY_KPEQUAL

        _ => return None,
    })
}

/// `KeyCharacterMap.COMBINING_ACCENT`: the value is a dead key; the low
/// bits are Android's spacing accent (`ACCENT_*` in KeyCharacterMap.java).
pub const ANDROID_COMBINING_ACCENT: u32 = 0x8000_0000;

/// What one Android key types per its `KeyCharacterMap`: plain, Shift,
/// AltGr (right Alt), Shift+AltGr. 0 is nothing.
pub struct AndroidKey {
    pub keycode: i32,
    pub chars: [u32; 4],
}

/// An XKB keymap (text v1) whose printable keys type what the Android
/// layout makes them type; everything else is the default `us` keymap's.
/// Keys are placed by [`android_to_evdev`], the same table key events
/// go through, so a keycode always lands on its own characters. `name`
/// turns a Unicode scalar into a keysym name (xkbcommon at runtime).
pub fn xkb_keymap(keys: &[AndroidKey], name: impl Fn(u32) -> Option<String>) -> String {
    let mut lines = Vec::new();
    let mut altgr = false;
    for key in keys {
        let Some(xkb_name) = android_to_evdev(key.keycode).and_then(xkb_key_name) else {
            continue;
        };
        let syms: Vec<Option<String>> = key.chars.iter().map(|&c| keysym(c, &name)).collect();
        if syms[0].is_none() {
            continue;
        }
        let four = syms[2].is_some() || syms[3].is_some();
        altgr |= four;
        let alpha = is_case_pair(key.chars[0], key.chars[1]);
        let ty = match (four, alpha) {
            (false, false) => "TWO_LEVEL",
            (false, true) => "ALPHABETIC",
            (true, false) => "FOUR_LEVEL",
            (true, true) => "FOUR_LEVEL_SEMIALPHABETIC",
        };
        let levels = if four { 4 } else { 2 };
        let list = syms[..levels]
            .iter()
            .map(|s| s.as_deref().unwrap_or("NoSymbol"))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "        override key <{xkb_name}> {{ type= \"{ty}\", symbols[Group1]= [ {list} ] }};"
        ));
    }
    let level3 = if altgr { "+level3(ralt_switch)" } else { "" };
    format!(
        "xkb_keymap {{\n\
         \x20   xkb_keycodes {{ include \"evdev+aliases(qwerty)\" }};\n\
         \x20   xkb_types {{ include \"complete\" }};\n\
         \x20   xkb_compat {{ include \"complete\" }};\n\
         \x20   xkb_symbols {{\n\
         \x20       include \"pc+us+inet(evdev){level3}\"\n\
         {}\n\
         \x20   }};\n\
         }};\n",
        lines.join("\n"),
    )
}

/// XKB name of a printable key's evdev code (xkeyboard-config's evdev
/// keycodes); None for keys the generated keymap leaves alone.
fn xkb_key_name(evdev: u32) -> Option<String> {
    let (row, first) = match evdev {
        2..=13 => ("AE", 2),
        16..=27 => ("AD", 16),
        30..=40 => ("AC", 30),
        44..=53 => ("AB", 44),
        41 => return Some("TLDE".into()),
        43 => return Some("BKSL".into()),
        86 => return Some("LSGT".into()),
        89 => return Some("AB11".into()),
        _ => return None,
    };
    Some(format!("{row}{:02}", evdev - first + 1))
}

/// Keysym name for an Android `KeyCharacterMap.get` value.
fn keysym(value: u32, name: &impl Fn(u32) -> Option<String>) -> Option<String> {
    if value == 0 {
        return None;
    }
    if value & ANDROID_COMBINING_ACCENT != 0 {
        let accent = value & !ANDROID_COMBINING_ACCENT;
        return dead_key(accent).map(str::to_owned).or_else(|| name(accent));
    }
    if value < 0x20 || (0x7f..0xa0).contains(&value) {
        return None;
    }
    name(value)
}

/// XKB dead keysym for Android's spacing accent of a dead key.
fn dead_key(accent: u32) -> Option<&'static str> {
    Some(match accent {
        0xb4 | 0x27 => "dead_acute",
        0x2cb | 0x60 => "dead_grave",
        0x2c6 | 0x5e => "dead_circumflex",
        0x2dc | 0x7e => "dead_tilde",
        0xa8 | 0x22 => "dead_diaeresis",
        0xaf => "dead_macron",
        0x2d8 => "dead_breve",
        0x2d9 => "dead_abovedot",
        0x2da => "dead_abovering",
        0x2dd => "dead_doubleacute",
        0x2c7 => "dead_caron",
        0xb8 => "dead_cedilla",
        0x2db => "dead_ogonek",
        0x2c0 => "dead_hook",
        0x2e => "dead_belowdot",
        0x2cd => "dead_belowmacron",
        0x2d => "dead_stroke",
        0x1fbd => "dead_psili",
        0x2bd => "dead_dasia",
        _ => return None,
    })
}

/// A lowercase letter over its uppercase form: Caps Lock applies.
fn is_case_pair(lower: u32, upper: u32) -> bool {
    if (lower | upper) & ANDROID_COMBINING_ACCENT != 0 {
        return false;
    }
    let (Some(l), Some(u)) = (char::from_u32(lower), char::from_u32(upper)) else {
        return false;
    };
    let mut up = l.to_uppercase();
    l.is_lowercase() && up.next() == Some(u) && up.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(c: u32) -> Option<String> {
        Some(format!("U{c:04X}"))
    }

    #[test]
    fn german_keys() {
        let keys = [
            AndroidKey { keycode: 45, chars: ['q' as u32, 'Q' as u32, '@' as u32, '@' as u32] },
            AndroidKey { keycode: 76, chars: [0xdf, '?' as u32, '\\' as u32, '\\' as u32] },
            AndroidKey { keycode: 74, chars: [0xf6, 0xd6, 0, 0] },
            AndroidKey { keycode: 68, chars: [0x2c6 | ANDROID_COMBINING_ACCENT, 0xb0, 0, 0] },
            AndroidKey { keycode: 81, chars: ['<' as u32, '>' as u32, '|' as u32, '|' as u32] },
            // Unmapped keycode and a key with no base character: skipped.
            AndroidKey { keycode: 17, chars: ['*' as u32, 0, 0, 0] },
            AndroidKey { keycode: 29, chars: [0, 'A' as u32, 0, 0] },
        ];
        let km = xkb_keymap(&keys, name);
        assert!(km.contains("include \"pc+us+inet(evdev)+level3(ralt_switch)\""), "{km}");
        assert!(km.contains(
            "override key <AD01> { type= \"FOUR_LEVEL_SEMIALPHABETIC\", symbols[Group1]= [ U0071, U0051, U0040, U0040 ] };"
        ), "{km}");
        assert!(km.contains("override key <AB10> { type= \"FOUR_LEVEL\", symbols[Group1]= [ U00DF, U003F, U005C, U005C ] };"), "{km}");
        assert!(km.contains("override key <AC10> { type= \"ALPHABETIC\", symbols[Group1]= [ U00F6, U00D6 ] };"), "{km}");
        assert!(km.contains("override key <TLDE> { type= \"TWO_LEVEL\", symbols[Group1]= [ dead_circumflex, U00B0 ] };"), "{km}");
        assert!(km.contains("override key <LSGT> {"), "{km}");
        assert_eq!(km.matches("override key").count(), 5, "{km}");
    }

    #[test]
    fn no_altgr_keeps_right_alt() {
        let keys = [AndroidKey { keycode: 29, chars: ['a' as u32, 'A' as u32, 0, 0] }];
        let km = xkb_keymap(&keys, name);
        assert!(km.contains("include \"pc+us+inet(evdev)\""), "{km}");
    }

    #[test]
    fn key_names() {
        assert_eq!(xkb_key_name(2).as_deref(), Some("AE01"));
        assert_eq!(xkb_key_name(13).as_deref(), Some("AE12"));
        assert_eq!(xkb_key_name(16).as_deref(), Some("AD01"));
        assert_eq!(xkb_key_name(40).as_deref(), Some("AC11"));
        assert_eq!(xkb_key_name(53).as_deref(), Some("AB10"));
        assert_eq!(xkb_key_name(57), None);
    }
}
