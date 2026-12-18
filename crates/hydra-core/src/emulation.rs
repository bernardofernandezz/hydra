//! Platform names to emulator systems and RetroArch platforms. The one copy:
//! `hydra-emulators::known` re-exports these.

/// `/\bword\b/` on a lowercased string (ASCII letters, digits and `_` are
/// word characters).
fn has_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    text.match_indices(word).any(|(at, _)| {
        let end = at + word.len();
        (at == 0 || !is_word(bytes[at - 1])) && (end >= bytes.len() || !is_word(bytes[end]))
    })
}

/// `/a\s*b\s*c/`: the parts in order, any whitespace between them.
fn has_spaced(text: &str, parts: &[&str]) -> bool {
    let Some((first, rest)) = parts.split_first() else {
        return true;
    };
    text.match_indices(first).any(|(at, _)| {
        let mut tail = &text[at + first.len()..];
        rest.iter()
            .all(|part| match tail.trim_start().strip_prefix(part) {
                Some(after) => {
                    tail = after;
                    true
                }
                None => false,
            })
    })
}

/// `/playstation(?!\s*(?:[5-9]|vita))/`: a PlayStation that isn't the 5
/// and later or the Vita.
fn is_first_playstation(text: &str) -> bool {
    text.match_indices("playstation").any(|(at, word)| {
        let rest = text[at + word.len()..].trim_start();
        !(rest.starts_with(|c: char| ('5'..='9').contains(&c)) || rest.starts_with("vita"))
    })
}

/// The name without a leading "nintendo " (trimmed): "nintendo wii" ->
/// "wii".
fn without_nintendo(text: &str) -> &str {
    let trimmed = text.trim();
    trimmed
        .strip_prefix("nintendo")
        .filter(|r| r.starts_with(char::is_whitespace))
        .map(str::trim_start)
        .unwrap_or(trimmed)
}

/// The emulator system: "psp", "vita", "ps4", "ps3", "ps2", "ps1",
/// "dolphin" (GameCube and Wii), "wiiu", "3ds", "nds", "switch" or
/// "xbox360". The names are LaunchBox's ("Sony Playstation Vita", "Nintendo
/// Wii U", "Microsoft Xbox 360") or a console's own; the Switch 2, the
/// original Xbox and the Xbox One are none of them.
pub fn platform_to_system(platform: Option<&str>) -> Option<&'static str> {
    let p = platform.filter(|p| !p.is_empty())?.to_lowercase();
    if has_spaced(&p, &["playstation", "portable"]) || has_word(&p, "psp") {
        return Some("psp");
    }
    if has_spaced(&p, &["playstation", "vita"]) || has_word(&p, "vita") || has_word(&p, "psvita") {
        return Some("vita");
    }
    if has_spaced(&p, &["playstation", "4"]) || has_word(&p, "ps4") {
        return Some("ps4");
    }
    if has_spaced(&p, &["playstation", "3"]) || has_word(&p, "ps3") {
        return Some("ps3");
    }
    if has_spaced(&p, &["playstation", "2"]) || has_word(&p, "ps2") {
        return Some("ps2");
    }
    if is_first_playstation(&p) || has_word(&p, "ps1") || has_word(&p, "psx") {
        return Some("ps1");
    }
    if has_spaced(&p, &["game", "cube"]) {
        return Some("dolphin");
    }
    if has_spaced(&p, &["xbox", "360"]) || has_word(&p, "x360") {
        return Some("xbox360");
    }
    if has_word(&p, "3ds") {
        return Some("3ds");
    }
    // /^(nintendo\s+)?(wii|wii\s*u|n?ds|switch)$/ on the trimmed name
    match without_nintendo(&p) {
        "wii" => Some("dolphin"),
        "ds" | "nds" => Some("nds"),
        "switch" => Some("switch"),
        rest if rest.split_whitespace().collect::<String>() == "wiiu" => Some("wiiu"),
        _ => None,
    }
}

/// The RetroArch platform: "gba", "gbc", "gb", "n64", "snes" or "nes".
pub fn platform_to_retroarch_platform(platform: Option<&str>) -> Option<&'static str> {
    let p = platform.filter(|p| !p.is_empty())?.to_lowercase();
    if has_spaced(&p, &["game", "boy", "advance"]) || has_word(&p, "gba") {
        return Some("gba");
    }
    if has_spaced(&p, &["game", "boy", "color"]) || has_word(&p, "gbc") {
        return Some("gbc");
    }
    if has_spaced(&p, &["game", "boy"]) || has_word(&p, "gb") {
        return Some("gb");
    }
    if has_spaced(&p, &["nintendo", "64"]) || has_word(&p, "n64") {
        return Some("n64");
    }
    if has_spaced(&p, &["super", "nintendo"]) || has_word(&p, "snes") {
        return Some("snes");
    }
    if has_spaced(&p, &["nintendo", "entertainment", "system"])
        || has_word(&p, "nes")
        || has_word(&p, "famicom")
    {
        return Some("nes");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(platform: &str) -> Option<&'static str> {
        platform_to_system(Some(platform))
    }

    #[test]
    fn launchbox_platforms_map_to_their_systems() {
        let cases = [
            ("Sony Playstation", Some("ps1")),
            ("Sony Playstation 2", Some("ps2")),
            ("Sony Playstation 3", Some("ps3")),
            ("Sony Playstation 4", Some("ps4")),
            ("Sony PSP", Some("psp")),
            ("Sony Playstation Vita", Some("vita")),
            ("Nintendo GameCube", Some("dolphin")),
            ("Nintendo Wii", Some("dolphin")),
            ("Nintendo Wii U", Some("wiiu")),
            ("Nintendo DS", Some("nds")),
            ("Nintendo 3DS", Some("3ds")),
            ("Nintendo Switch", Some("switch")),
            ("Microsoft Xbox 360", Some("xbox360")),
        ];
        for (platform, expected) in cases {
            assert_eq!(system(platform), expected, "{platform}");
        }
    }

    #[test]
    fn console_names_without_the_maker() {
        assert_eq!(system("PlayStation Vita"), Some("vita"));
        assert_eq!(system("PS Vita"), Some("vita"));
        assert_eq!(system("Wii U"), Some("wiiu"));
        assert_eq!(system("WiiU"), Some("wiiu"));
        assert_eq!(system("Xbox 360"), Some("xbox360"));
        assert_eq!(system("3DS"), Some("3ds"));
        assert_eq!(system("NDS"), Some("nds"));
        assert_eq!(system("Switch"), Some("switch"));
    }

    #[test]
    fn neighbours_are_not_taken() {
        for platform in [
            "Nintendo Switch 2",
            "Microsoft Xbox",
            "Microsoft Xbox One",
            "Microsoft Xbox Series X/S",
            "Sony Playstation 5",
            "Sony PocketStation",
            "Nintendo Game Boy",
            "Nintendo 64",
            "Nintendo Entertainment System",
            "Nintendo Virtual Boy",
        ] {
            assert_eq!(system(platform), None, "{platform}");
        }
        assert_eq!(system(""), None);
        assert_eq!(platform_to_system(None), None);
    }

    #[test]
    fn new_systems_are_not_retroarch_platforms() {
        for platform in [
            "Nintendo DS",
            "Nintendo 3DS",
            "Nintendo Wii U",
            "Nintendo Switch",
            "Sony Playstation Vita",
            "Microsoft Xbox 360",
        ] {
            assert_eq!(
                platform_to_retroarch_platform(Some(platform)),
                None,
                "{platform}"
            );
        }
    }
}
