//! A short, game-independent summary of a stats document, for the game page:
//! the save it describes, its play time, a few headline numbers, progress
//! meters and lists of what was done. Built from the document's shape and
//! field names alone, so a new parser shows up without code of its own.
//!
//! The document's most recent save (slot, profile, character) is the one
//! summarized. Its fields are walked a few levels deep:
//! - a number whose name holds a headline word (level, deaths, money, …)
//!   is a stat; ids, flags, timestamps and the like are skipped,
//! - a `…Percent` number from 0 to 100 is a meter out of 100,
//! - an object with a `total` and a count (`found`, `count`, `defeated`, …)
//!   is a meter, and the names it lists are its list,
//! - an array of names, or of named objects with a done flag (`defeated`,
//!   `unlocked`, …), under a progress word (bosses, quests, endings, …) is
//!   a list.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Bump when the same document gives a different overview, so stored
/// overviews are built again.
pub const VERSION: u32 = 1;

const MAX_DEPTH: usize = 3;
const MAX_STATS: usize = 8;
const MAX_METERS: usize = 8;
const MAX_LISTS: usize = 6;
/// Names kept per list; the rest are counted in [`List::total`].
const MAX_ITEMS: usize = 40;
const MAX_TEXT: usize = 64;

/// Collections of saves, in the order they are looked for.
const COLLECTIONS: &[&str] = &[
    "slots",
    "saves",
    "saveSets",
    "characters",
    "players",
    "profiles",
];
/// Words that make a number a headline stat.
const STAT_WORDS: &[&str] = &[
    "level",
    "levels",
    "death",
    "deaths",
    "died",
    "kill",
    "kills",
    "killed",
    "money",
    "gold",
    "cash",
    "coins",
    "funds",
    "credits",
    "runes",
    "souls",
    "geo",
    "rosaries",
    "sen",
    "xp",
    "experience",
    "score",
    "day",
    "days",
    "chapter",
    "act",
    "cycle",
    "rank",
    "wins",
    "streak",
    "bounty",
    "honor",
    "reputation",
    "defeated",
    "completed",
    "discovered",
    "collected",
    "unlocked",
];
/// Words that make a short text a stat.
const TEXT_WORDS: &[&str] = &[
    "class",
    "difficulty",
    "chapter",
    "location",
    "area",
    "region",
    "mission",
    "quest",
    "stage",
    "ending",
    "origin",
    "race",
];
/// Words that make an array of names a list.
const LIST_WORDS: &[&str] = &[
    "boss",
    "bosses",
    "quest",
    "quests",
    "ending",
    "endings",
    "achievement",
    "achievements",
    "trophies",
    "chapter",
    "chapters",
    "mission",
    "missions",
    "story",
    "regions",
    "areas",
    "defeated",
    "completed",
    "cleared",
    "discovered",
];
/// Words that keep a field out of every stat, meter and list.
const SKIP_WORDS: &[&str] = &[
    "id",
    "ids",
    "flag",
    "flags",
    "type",
    "version",
    "index",
    "offset",
    "hash",
    "seed",
    "max",
    "min",
    "cap",
    "limit",
    "required",
    "cost",
    "price",
    "ms",
    "at",
    "timestamp",
    "ticks",
    "raw",
    "unknown",
    "emulator",
    "steam",
    "settings",
    "options",
    "integrity",
    "file",
    "files",
    "path",
    "source",
    "variant",
    "dlc",
    "base",
];
/// Field names of an object's count, for a meter.
const DONE_KEYS: &[&str] = &[
    "found",
    "count",
    "collected",
    "unlocked",
    "defeated",
    "completed",
    "done",
    "discovered",
    "obtained",
    "owned",
];
/// Field names of an object's names, for a meter's list.
const NAME_LIST_KEYS: &[&str] = &["names", "ids", "items", "list", "entries"];
/// Flags that mark a named entry done.
const DONE_FLAGS: &[&str] = &[
    "defeated",
    "unlocked",
    "completed",
    "done",
    "found",
    "collected",
    "discovered",
    "obtained",
    "cleared",
    "killed",
];
/// Leaf names too vague to label a value: their parent's name is used.
const GENERIC_LEAVES: &[&str] = &[
    "value", "total", "count", "percent", "progress", "current", "amount",
];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// The save's own name (a character, a profile), when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_name: Option<String>,
    /// How many saves the document holds; the overview shows one.
    #[serde(default)]
    pub saves: usize,
    /// The save's play time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_time_seconds: Option<u64>,
    #[serde(default)]
    pub stats: Vec<Stat>,
    #[serde(default)]
    pub meters: Vec<Meter>,
    #[serde(default)]
    pub lists: Vec<List>,
}

impl Overview {
    /// Nothing worth showing.
    pub fn is_empty(&self) -> bool {
        self.play_time_seconds.is_none()
            && self.stats.is_empty()
            && self.meters.is_empty()
            && self.lists.is_empty()
    }
}

/// A field is shown by its `key` (the document's camelCase name), which a UI
/// may translate, else by `label`, the key in words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    pub key: String,
    pub label: String,
    pub value: StatValue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum StatValue {
    Number(f64),
    Text(String),
}

/// `done` of `total`; a percentage is out of 100.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meter {
    pub key: String,
    pub label: String,
    pub done: f64,
    pub total: f64,
    #[serde(default)]
    pub percent: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct List {
    pub key: String,
    pub label: String,
    /// The first names.
    pub items: Vec<String>,
    /// How many names there are.
    pub total: usize,
}

/// The overview of one stats document (`GameStats::data`).
pub fn overview(data: &Value) -> Overview {
    let Some(root) = data.as_object() else {
        return Overview::default();
    };
    let (save, saves) = focus(root, 0);
    let mut walk = Walk::default();
    walk.object(save, None, 0);

    let mut out = Overview {
        save_name: save
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty() && name.chars().count() <= MAX_TEXT)
            .map(str::to_string),
        saves,
        play_time_seconds: walk.play_time.map(|(_, seconds)| seconds),
        ..Overview::default()
    };
    // Shallow fields first: they describe the save, deeper ones its parts.
    walk.stats.sort_by_key(|(depth, _)| *depth);
    walk.meters.sort_by_key(|(depth, _)| *depth);
    walk.lists.sort_by_key(|(depth, _)| *depth);
    for (_, stat) in walk.stats {
        if out.stats.len() < MAX_STATS && !out.stats.iter().any(|s| s.label == stat.label) {
            out.stats.push(stat);
        }
    }
    for (_, meter) in walk.meters {
        if out.meters.len() < MAX_METERS && !out.meters.iter().any(|m| m.label == meter.label) {
            out.meters.push(meter);
        }
    }
    for (_, list) in walk.lists {
        if out.lists.len() < MAX_LISTS && !out.lists.iter().any(|l| l.label == list.label) {
            out.lists.push(list);
        }
    }
    out
}

/// The save to summarize and how many saves its collection holds: the most
/// recent entry of the first collection of saves, followed into nested
/// collections (a save set's slots). The document itself when it has none.
fn focus(object: &Map<String, Value>, depth: usize) -> (&Map<String, Value>, usize) {
    if depth > 2 {
        return (object, 1);
    }
    for key in COLLECTIONS {
        let entries: Vec<&Map<String, Value>> = match object.get(*key) {
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_object).collect(),
            _ => continue,
        };
        let Some(latest) = latest(&entries) else {
            continue;
        };
        let (inner, inner_count) = focus(latest, depth + 1);
        let count = if std::ptr::eq(inner, latest) {
            entries.len()
        } else {
            inner_count
        };
        return (inner, count);
    }
    (object, usize::from(!object.is_empty()))
}

/// The entry saved last, else the one played longest, else the first.
fn latest<'a>(entries: &[&'a Map<String, Value>]) -> Option<&'a Map<String, Value>> {
    let saved = |entry: &Map<String, Value>| find_number(entry, is_saved_time);
    let played =
        |entry: &Map<String, Value>| find_number(entry, |key| play_time_unit(key).is_some());
    if entries.iter().any(|e| saved(e).is_some()) {
        return entries
            .iter()
            .copied()
            .max_by(|a, b| cmp_opt(saved(a), saved(b)));
    }
    if entries.iter().any(|e| played(e).is_some()) {
        return entries
            .iter()
            .copied()
            .max_by(|a, b| cmp_opt(played(a), played(b)));
    }
    entries.first().copied()
}

fn cmp_opt(a: Option<f64>, b: Option<f64>) -> std::cmp::Ordering {
    a.unwrap_or(f64::MIN).total_cmp(&b.unwrap_or(f64::MIN))
}

/// The first number under a key `pick` accepts, in the entry or one object
/// down (a slot's `summary`).
fn find_number(entry: &Map<String, Value>, pick: impl Fn(&str) -> bool) -> Option<f64> {
    let direct = entry
        .iter()
        .find(|(key, value)| pick(key) && value.is_number())
        .and_then(|(_, value)| value.as_f64());
    direct.or_else(|| {
        entry
            .values()
            .filter_map(Value::as_object)
            .find_map(|inner| {
                inner
                    .iter()
                    .find(|(key, value)| pick(key) && value.is_number())
                    .and_then(|(_, value)| value.as_f64())
            })
    })
}

fn is_saved_time(key: &str) -> bool {
    key.starts_with("savedAt")
        || matches!(
            key,
            "modifiedAtMs" | "timestamp" | "lastSavedAt" | "lastSaved"
        )
}

/// Seconds per unit of a play time field, by its name.
fn play_time_unit(key: &str) -> Option<f64> {
    let lower = key.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("playtime")
        .or_else(|| lower.strip_prefix("playedtime"))
        .or_else(|| lower.strip_prefix("timeplayed"))
        .or_else(|| lower.strip_prefix("totalplaytime"))?;
    match rest {
        "" | "seconds" | "secs" | "s" => Some(1.0),
        "ms" | "milliseconds" => Some(0.001),
        "minutes" | "mins" => Some(60.0),
        "hours" => Some(3600.0),
        _ => None,
    }
}

#[derive(Default)]
struct Walk {
    /// The shallowest play time: (depth, seconds).
    play_time: Option<(usize, u64)>,
    stats: Vec<(usize, Stat)>,
    meters: Vec<(usize, Meter)>,
    lists: Vec<(usize, List)>,
}

impl Walk {
    fn object(&mut self, object: &Map<String, Value>, parent: Option<&str>, depth: usize) {
        for (key, value) in object {
            self.field(key, parent, value, depth);
        }
    }

    fn field(&mut self, key: &str, parent: Option<&str>, value: &Value, depth: usize) {
        let words = words(key);
        if let Some(unit) = play_time_unit(key)
            && let Some(number) = value.as_f64()
            && number >= 0.0
        {
            let seconds = (number * unit).round() as u64;
            if self.play_time.is_none_or(|(d, _)| depth < d) {
                self.play_time = Some((depth, seconds));
            }
            return;
        }
        if is_saved_time(key) || words.iter().any(|w| SKIP_WORDS.contains(&w.as_str())) {
            return;
        }
        let label_key = label_key(key, parent);
        match value {
            Value::Number(number) => {
                let Some(number) = number.as_f64() else {
                    return;
                };
                let last = words.last().map(String::as_str);
                if matches!(last, Some("percent" | "percentage")) && (0.0..=100.0).contains(&number)
                {
                    self.meters.push((
                        depth,
                        Meter {
                            label: humanize(&label_key),
                            key: label_key,
                            done: number,
                            total: 100.0,
                            percent: true,
                        },
                    ));
                } else if words.iter().any(|w| STAT_WORDS.contains(&w.as_str())) {
                    self.stats.push((
                        depth,
                        Stat {
                            label: humanize(&label_key),
                            key: label_key,
                            value: StatValue::Number(number),
                        },
                    ));
                }
            }
            Value::String(text) => {
                let text = text.trim();
                if !text.is_empty()
                    && text.chars().count() <= MAX_TEXT
                    && words.iter().any(|w| TEXT_WORDS.contains(&w.as_str()))
                {
                    self.stats.push((
                        depth,
                        Stat {
                            label: humanize(&label_key),
                            key: label_key,
                            value: StatValue::Text(text.to_string()),
                        },
                    ));
                }
            }
            Value::Object(inner) => {
                if let Some((done, total)) = counted(inner) {
                    self.meters.push((
                        depth,
                        Meter {
                            label: humanize(&label_key),
                            key: label_key.clone(),
                            done,
                            total,
                            percent: false,
                        },
                    ));
                    if let Some(names) = NAME_LIST_KEYS
                        .iter()
                        .find_map(|k| inner.get(*k))
                        .and_then(|names| list_names(names))
                    {
                        self.push_list(depth, label_key, names);
                    }
                } else if depth < MAX_DEPTH {
                    self.object(inner, Some(key), depth + 1);
                }
            }
            Value::Array(items) => {
                if !words.iter().any(|w| LIST_WORDS.contains(&w.as_str())) {
                    return;
                }
                if let Some(names) = list_names(value) {
                    self.push_list(depth, label_key, names);
                } else if let Some((names, total)) = flagged_names(items) {
                    self.meters.push((
                        depth,
                        Meter {
                            label: humanize(&label_key),
                            key: label_key.clone(),
                            done: names.len() as f64,
                            total: total as f64,
                            percent: false,
                        },
                    ));
                    self.push_list(depth, label_key, names);
                }
            }
            Value::Bool(_) | Value::Null => {}
        }
    }

    fn push_list(&mut self, depth: usize, key: String, names: Vec<String>) {
        if names.is_empty() {
            return;
        }
        let total = names.len();
        let items = names.into_iter().take(MAX_ITEMS).collect();
        self.lists.push((
            depth,
            List {
                label: humanize(&key),
                key,
                items,
                total,
            },
        ));
    }
}

/// `(done, total)` of an object with a positive `total` and a count no
/// larger than it.
fn counted(object: &Map<String, Value>) -> Option<(f64, f64)> {
    let total = object.get("total")?.as_f64().filter(|t| *t > 0.0)?;
    let done = DONE_KEYS
        .iter()
        .find_map(|key| object.get(*key).and_then(Value::as_f64))?;
    (0.0..=total).contains(&done).then_some((done, total))
}

/// The names of an array of names, or of objects with a `name` and no done
/// flag (`[{ id, name }]`). `None` for anything else.
fn list_names(value: &Value) -> Option<Vec<String>> {
    let items = value.as_array()?;
    if items.is_empty() {
        return None;
    }
    let mut names = Vec::new();
    for item in items {
        match item {
            Value::String(name) => names.push(name.trim().to_string()),
            Value::Object(entry) if !entry.keys().any(|k| DONE_FLAGS.contains(&k.as_str())) => {
                // an id without a known name is skipped, not shown as a number
                if let Some(name) = entry.get("name").and_then(Value::as_str) {
                    names.push(name.trim().to_string());
                }
            }
            _ => return None,
        }
    }
    names.retain(|name| !name.is_empty() && name.chars().count() <= MAX_TEXT * 2);
    Some(names)
}

/// The names of the done entries of an array of `{ name, <done flag> }`,
/// and how many entries it holds.
fn flagged_names(items: &[Value]) -> Option<(Vec<String>, usize)> {
    let mut names = Vec::new();
    let mut total = 0;
    for item in items {
        let entry = item.as_object()?;
        let done = DONE_FLAGS
            .iter()
            .find_map(|flag| entry.get(*flag).and_then(Value::as_bool))?;
        total += 1;
        if done && let Some(name) = entry.get("name").and_then(Value::as_str) {
            names.push(name.trim().to_string());
        }
    }
    (total > 0).then_some((names, total))
}

/// The key a value is labeled by: its own, else its parent's when its own
/// says nothing (`completion.percent` is "Completion").
fn label_key(key: &str, parent: Option<&str>) -> String {
    let leaf = words(key);
    let generic = leaf.len() == 1 && GENERIC_LEAVES.contains(&leaf[0].as_str());
    match parent {
        Some(parent) if generic => parent.to_string(),
        _ => key.to_string(),
    }
}

/// The lowercase words of a camelCase or snake_case name.
fn words(key: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut previous: Option<char> = None;
    for c in key.chars() {
        let boundary = match previous {
            _ if !c.is_alphanumeric() => {
                if !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                }
                previous = None;
                continue;
            }
            Some(p) => {
                (c.is_uppercase() && !p.is_uppercase())
                    || (c.is_ascii_digit() != p.is_ascii_digit())
            }
            None => false,
        };
        if boundary && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        current.extend(c.to_lowercase());
        previous = Some(c);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// `bossesDefeated` as "Bosses defeated".
pub fn humanize(key: &str) -> String {
    let text = words(key).join(" ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn words_and_labels() {
        assert_eq!(words("bossesDefeated"), ["bosses", "defeated"]);
        assert_eq!(words("ng_cycle"), ["ng", "cycle"]);
        assert_eq!(words("act2Quests"), ["act", "2", "quests"]);
        assert_eq!(words("HP"), ["hp"]);
        assert_eq!(humanize("runesHeld"), "Runes held");
        assert_eq!(humanize("playtimeSeconds"), "Playtime seconds");
        assert_eq!(label_key("percent", Some("completion")), "completion");
        assert_eq!(label_key("deaths", Some("progress")), "deaths");
    }

    #[test]
    fn play_time_units() {
        assert_eq!(play_time_unit("playtimeSeconds"), Some(1.0));
        assert_eq!(play_time_unit("playTimeSeconds"), Some(1.0));
        assert_eq!(play_time_unit("playTimeMs"), Some(0.001));
        assert_eq!(play_time_unit("playtime"), Some(1.0));
        assert_eq!(play_time_unit("playtimeBonus"), None);
        assert_eq!(play_time_unit("level"), None);
    }

    /// Shaped like ELDEN RING's document: files, then slots of nested
    /// sections with counted progress.
    #[test]
    fn summarizes_the_latest_slot() {
        let data = json!({
            "files": [{ "file": "ER0000.sl2", "variant": "vanilla", "version": 3 }],
            "slots": [
                {
                    "index": 0,
                    "name": "Old",
                    "playtimeSeconds": 600,
                    "summary": { "savedAtMs": 1_000 },
                    "character": { "level": 9 }
                },
                {
                    "index": 1,
                    "name": "Tarnished",
                    "playtimeSeconds": 361_800,
                    "summary": { "savedAtMs": 2_000 },
                    "character": {
                        "level": 150,
                        "classId": 3,
                        "class": "Samurai",
                        "runesHeld": 12_345,
                        "attributes": { "vigor": 60 },
                        "hp": { "current": 1900, "max": 1900 }
                    },
                    "progress": {
                        "deaths": 812,
                        "ngCycle": 1,
                        "story": ["Met Melina", "Reached the Roundtable Hold"],
                        "bosses": {
                            "found": 2,
                            "total": 207,
                            "baseFound": 2,
                            "baseTotal": 165,
                            "ids": ["Margit, the Fell Omen", "Godrick the Grafted"]
                        },
                        "graces": {
                            "found": 1,
                            "total": 400,
                            "ids": [{ "id": 71_000, "name": "Church of Elleh", "region": "Limgrave" }]
                        },
                        "npcs": [{ "name": "Ranni", "state": 3 }],
                        "colosseums": ["Limgrave"]
                    }
                }
            ]
        });
        let overview = overview(&data);
        assert_eq!(overview.save_name.as_deref(), Some("Tarnished"));
        assert_eq!(overview.saves, 2);
        assert_eq!(overview.play_time_seconds, Some(361_800));

        let stat = |label: &str| {
            overview
                .stats
                .iter()
                .find(|s| s.label == label)
                .map(|s| s.value.clone())
        };
        assert_eq!(stat("Level"), Some(StatValue::Number(150.0)));
        assert_eq!(stat("Class"), Some(StatValue::Text("Samurai".into())));
        assert_eq!(stat("Runes held"), Some(StatValue::Number(12_345.0)));
        assert_eq!(stat("Deaths"), Some(StatValue::Number(812.0)));
        assert_eq!(stat("Ng cycle"), Some(StatValue::Number(1.0)));
        assert_eq!(stat("Class id"), None);
        assert_eq!(stat("Vigor"), None);

        let meters: Vec<(&str, f64, f64)> = overview
            .meters
            .iter()
            .map(|m| (m.label.as_str(), m.done, m.total))
            .collect();
        assert_eq!(meters, [("Bosses", 2.0, 207.0), ("Graces", 1.0, 400.0)]);

        let lists: Vec<(&str, usize)> = overview
            .lists
            .iter()
            .map(|l| (l.label.as_str(), l.total))
            .collect();
        assert_eq!(lists, [("Bosses", 2), ("Graces", 1), ("Story", 2)]);
        assert_eq!(overview.lists[0].items[0], "Margit, the Fell Omen");
        assert_eq!(overview.lists[1].items, ["Church of Elleh"]);
    }

    #[test]
    fn percentages_and_flagged_lists() {
        let data = json!({
            "playthrough": {
                "completion": { "percent": 54.5 },
                "chapter": "Chapter 3",
                "playTimeMs": 7_200_000,
                "bosses": [
                    { "name": "Beast", "defeated": true },
                    { "name": "Witch", "defeated": false },
                    { "name": "King", "defeated": true }
                ],
                "savedAtMs": 1_700_000_000_000_i64
            }
        });
        let overview = overview(&data);
        assert_eq!(overview.saves, 1);
        assert_eq!(overview.save_name, None);
        assert_eq!(overview.play_time_seconds, Some(7_200));
        assert_eq!(
            overview.stats,
            [Stat {
                key: "chapter".into(),
                label: "Chapter".into(),
                value: StatValue::Text("Chapter 3".into()),
            }]
        );
        // shallowest first: the bosses sit one level above the percentage
        let bosses = &overview.meters[0];
        assert_eq!(
            (bosses.label.as_str(), bosses.done, bosses.total),
            ("Bosses", 2.0, 3.0)
        );
        let completion = &overview.meters[1];
        assert_eq!(
            (
                completion.label.as_str(),
                completion.done,
                completion.total,
                completion.percent
            ),
            ("Completion", 54.5, 100.0, true)
        );
        assert_eq!(overview.lists[0].items, ["Beast", "King"]);
    }

    #[test]
    fn follows_nested_save_sets_and_falls_back_to_play_time() {
        let data = json!({
            "saveSets": [{
                "slots": [
                    { "playTimeSeconds": 100, "chapter": 2 },
                    { "playTimeSeconds": 900, "chapter": 5 },
                    { "playTimeSeconds": 50, "chapter": 1 }
                ]
            }]
        });
        let overview = overview(&data);
        assert_eq!(overview.saves, 3);
        assert_eq!(overview.play_time_seconds, Some(900));
        assert_eq!(overview.stats[0].value, StatValue::Number(5.0));
    }

    #[test]
    fn nothing_to_show() {
        assert!(overview(&json!(null)).is_empty());
        assert!(overview(&json!({})).is_empty());
        assert!(overview(&json!({ "slots": [] })).is_empty());
        let only_ids = json!({ "slots": [{ "classId": 3, "flags": [1, 2], "version": 7 }] });
        assert!(overview(&only_ids).is_empty());
    }

    #[test]
    fn limits_and_round_trip() {
        let mut slot = Map::new();
        for i in 0..20 {
            slot.insert(format!("kills{i}"), json!(i));
        }
        slot.insert(
            "bosses".into(),
            Value::Array((0..100).map(|i| json!(format!("Boss {i}"))).collect()),
        );
        let overview = overview(&json!({ "slots": [Value::Object(slot)] }));
        assert_eq!(overview.stats.len(), MAX_STATS);
        assert_eq!(overview.lists[0].items.len(), MAX_ITEMS);
        assert_eq!(overview.lists[0].total, 100);
        let stored = serde_json::to_value(&overview).unwrap();
        assert_eq!(
            serde_json::from_value::<Overview>(stored).unwrap(),
            overview
        );
    }

    /// Every parser's empty document summarizes without a panic. Parsers
    /// return `None` for no files, so this feeds the walk odd shapes.
    #[test]
    fn odd_shapes() {
        for data in [
            json!({ "slots": [1, "two", null] }),
            json!({ "slots": { "not": "an array" } }),
            json!({ "bosses": [{ "name": 3, "defeated": "yes" }] }),
            json!({ "progress": { "found": 5, "total": 0 } }),
            json!({ "progress": { "found": 9, "total": 5 } }),
            json!({ "deathPercent": 250 }),
        ] {
            let _ = overview(&data);
        }
    }
}
