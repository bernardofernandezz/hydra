//! Which parser reads a library game. A Steam game is matched by its app id.
//! A copy from another shop is matched by the Steam game hydra-api's
//! catalogue links it to, and only when the catalogue links none, by its
//! title.

use serde_json::Value;

use crate::{Game, games};

/// Shops whose games may be matched by title. Steam has its app id; a
/// LaunchBox game is a console game run in an emulator, whose saves are not
/// the PC game's even when the titles match (God of War, Resident Evil 4).
const TITLE_SHOPS: &[&str] = &["epic", "custom"];

/// What the library knows about one game, for [`find_game_for`].
#[derive(Debug, Clone, Copy, Default)]
pub struct GameIdentity<'a> {
    pub shop: &'a str,
    pub object_id: &'a str,
    /// The Steam app id of the catalogue game this copy stands for: a
    /// library row's `catalogueGame.objectId` when its `shop` is `steam`.
    /// hydra-api sets it on an Epic copy of a game it also lists on Steam.
    pub catalogue_steam_app_id: Option<&'a str>,
    /// The game's title in the library.
    pub title: Option<&'a str>,
}

impl<'a> GameIdentity<'a> {
    /// A game with what its library row (`!games!shop:objectId`) knows: the
    /// catalogue game (`catalogueGame`, when on Steam) and the `title`.
    pub fn from_library_row(shop: &'a str, object_id: &'a str, row: Option<&'a Value>) -> Self {
        fn text<'v>(value: Option<&'v Value>, key: &str) -> Option<&'v str> {
            value
                .and_then(|value| value.get(key))
                .and_then(Value::as_str)
        }
        let catalogue = row.and_then(|row| row.get("catalogueGame"));
        GameIdentity {
            shop,
            object_id,
            catalogue_steam_app_id: (text(catalogue, "shop") == Some("steam"))
                .then(|| text(catalogue, "objectId"))
                .flatten(),
            title: text(row, "title"),
        }
    }
}

/// The parser of a library game: by Steam app id for a Steam game, else by
/// the Steam game the catalogue links it to, else (Epic and games added by
/// hand) by a title that names one game exactly. A copy the catalogue links
/// to a Steam game with no parser is not matched by its title.
pub fn find_game_for(identity: &GameIdentity<'_>) -> Option<&'static Game> {
    find_in(games::GAMES, identity)
}

fn find_in(list: &'static [Game], identity: &GameIdentity<'_>) -> Option<&'static Game> {
    let by_steam_id = |id: &str| list.iter().find(|game| game.steam_app_ids.contains(&id));
    if identity.shop == "steam" {
        return by_steam_id(identity.object_id);
    }
    if let Some(app_id) = identity.catalogue_steam_app_id.filter(|id| !id.is_empty()) {
        return by_steam_id(app_id);
    }
    if !TITLE_SHOPS.contains(&identity.shop) {
        return None;
    }
    let wanted = normalize_title(identity.title?);
    if wanted.is_empty() {
        return None;
    }
    let mut found = list.iter().filter(|game| {
        game.titles
            .iter()
            .any(|title| normalize_title(title) == wanted)
    });
    // A title two parsers list names neither for sure.
    match (found.next(), found.next()) {
        (Some(game), None) => Some(game),
        _ => None,
    }
}

/// A title as [`find_game_for`] compares it: lowercase, apostrophes and
/// trademark signs dropped, every other run of punctuation or spaces one
/// space. "Marvel’s Spider-Man™ 2" and "marvels spider man 2" are the same.
pub fn normalize_title(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut space = false;
    for c in title.chars() {
        match c {
            '\'' | '’' | '‘' | '`' | '™' | '®' | '©' => {}
            c if c.is_alphanumeric() => {
                if space && !out.is_empty() {
                    out.push(' ');
                }
                space = false;
                out.extend(c.to_lowercase());
            }
            _ => space = true,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_punctuation_case_and_marks() {
        assert_eq!(
            normalize_title("Marvel’s Spider-Man™ 2"),
            "marvels spider man 2"
        );
        assert_eq!(normalize_title("  R.E.P.O.  "), "r e p o");
        assert_eq!(
            normalize_title("Grand Theft Auto: San Andreas – The Definitive Edition"),
            "grand theft auto san andreas the definitive edition"
        );
        assert_eq!(
            normalize_title("God of War Ragnarök"),
            "god of war ragnarök"
        );
        assert_eq!(normalize_title("™"), "");
    }

    /// No two parsers list the same title, so no title is ambiguous.
    #[test]
    fn titles_are_unique_and_present() {
        let mut seen = std::collections::HashMap::new();
        for game in games::GAMES {
            assert!(!game.titles.is_empty(), "{} lists no title", game.slug);
            for title in game.titles {
                let key = normalize_title(title);
                assert!(!key.is_empty(), "{}: empty title", game.slug);
                if let Some(other) = seen.insert(key, game.slug) {
                    assert_eq!(other, game.slug, "{title} is listed twice");
                }
            }
        }
    }

    #[cfg(all(feature = "elden-ring", feature = "cyberpunk-2077"))]
    #[test]
    fn steam_games_match_by_app_id_only() {
        let game = |object_id, title| {
            find_game_for(&GameIdentity {
                shop: "steam",
                object_id,
                title,
                ..GameIdentity::default()
            })
            .map(|game| game.slug)
        };
        assert_eq!(game("1245620", None), Some("elden-ring"));
        // A Steam game is its app id: a matching title is not enough.
        assert_eq!(game("999999999", Some("Cyberpunk 2077")), None);
        assert_eq!(
            crate::find_game("steam", "1091500").map(|g| g.slug),
            Some("cyberpunk-2077")
        );
        assert!(crate::find_game("epic", "1091500").is_none());
    }

    #[cfg(all(feature = "cyberpunk-2077", feature = "elden-ring"))]
    #[test]
    fn other_shops_match_by_catalogue_steam_id_first() {
        let epic = |catalogue_steam_app_id, title| {
            find_game_for(&GameIdentity {
                shop: "epic",
                object_id: "77f2b98e2cef40c8a7437518bf420e47",
                catalogue_steam_app_id,
                title,
            })
            .map(|game| game.slug)
        };
        assert_eq!(epic(Some("1091500"), None), Some("cyberpunk-2077"));
        // The catalogue's link wins over the title.
        assert_eq!(
            epic(Some("1091500"), Some("ELDEN RING")),
            Some("cyberpunk-2077")
        );
        // Linked to a Steam game with no parser: not matched by title.
        assert_eq!(epic(Some("10"), Some("Cyberpunk 2077")), None);
        // No link: the title decides.
        assert_eq!(epic(None, Some("Cyberpunk 2077")), Some("cyberpunk-2077"));
        assert_eq!(
            epic(Some(""), Some("cyberpunk 2077")),
            Some("cyberpunk-2077")
        );
    }

    #[cfg(all(
        feature = "cyberpunk-2077",
        feature = "god-of-war",
        feature = "grand-theft-auto-5"
    ))]
    #[test]
    fn titles_match_whole_and_only_for_pc_shops() {
        let title = |shop, title| {
            find_game_for(&GameIdentity {
                shop,
                object_id: "0b6b0f9d-6f6b-4c9e-a6a2-3d1f2a1c9e10",
                title: Some(title),
                ..GameIdentity::default()
            })
            .map(|game| game.slug)
        };
        assert_eq!(title("custom", "CYBERPUNK 2077™"), Some("cyberpunk-2077"));
        assert_eq!(title("custom", "God of War"), Some("god-of-war"));
        assert_eq!(
            title("epic", "Grand Theft Auto V: Premium Edition"),
            Some("grand-theft-auto-5")
        );
        // Not a prefix or a substring match.
        assert_eq!(title("custom", "Cyberpunk"), None);
        assert_eq!(title("custom", "Cyberpunk 2077 Ultimate"), None);
        assert_eq!(title("custom", "God of War III"), None);
        assert_eq!(title("custom", "Grand Theft Auto: San Andreas"), None);
        assert_eq!(title("custom", ""), None);
        // An emulated console game never matches a PC parser by title.
        assert_eq!(title("launchbox", "God of War"), None);
        // Unknown shops don't either.
        assert_eq!(title("hydra", "Cyberpunk 2077"), None);
    }

    #[cfg(all(feature = "cyberpunk-2077", feature = "elden-ring"))]
    #[test]
    fn library_rows() {
        let slug = |shop, row: serde_json::Value| {
            find_game_for(&GameIdentity::from_library_row(shop, "id", Some(&row))).map(|g| g.slug)
        };
        let linked = serde_json::json!({
            "title": "ELDEN RING",
            "catalogueGame": { "shop": "steam", "objectId": "1091500" }
        });
        assert_eq!(slug("epic", linked), Some("cyberpunk-2077"));
        // A catalogue game on another shop is no Steam link: the title decides.
        let unlinked = serde_json::json!({
            "title": "ELDEN RING",
            "catalogueGame": { "shop": "epic", "objectId": "1091500" }
        });
        assert_eq!(slug("epic", unlinked), Some("elden-ring"));
        assert_eq!(slug("custom", serde_json::json!({ "title": 7 })), None);
        let identity = GameIdentity::from_library_row("custom", "id", None);
        assert!(find_game_for(&identity).is_none());
    }

    /// Bare names a remake shares with its original match neither.
    #[cfg(all(feature = "resident-evil-4-remake", feature = "resident-evil-4-2005"))]
    #[test]
    fn shared_remake_names_match_nothing() {
        for name in ["Resident Evil 4", "Resident Evil 2", "SILENT HILL 2"] {
            let identity = GameIdentity {
                shop: "custom",
                object_id: "x",
                title: Some(name),
                ..GameIdentity::default()
            };
            assert!(find_game_for(&identity).is_none(), "{name}");
        }
        let identity = GameIdentity {
            shop: "custom",
            object_id: "x",
            title: Some("Resident Evil 4 (2005)"),
            ..GameIdentity::default()
        };
        assert_eq!(
            find_game_for(&identity).map(|g| g.slug),
            Some("resident-evil-4-2005")
        );
    }
}
