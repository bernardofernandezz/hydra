//! Save stats: reads the save files of a game that has a parser in
//! `hydra-save-stats` into the game's stats document, and sends it to the API
//! (`PUT /profile/games/:shop/:objectId/save-stats`). For every signed-in
//! user, with or without a cloud subscription, while the API's `SAVE_STATS`
//! feature flag is on.
//!
//! It runs when such a game closes, after the cloud save post-exit sync,
//! whose hashing has just read the changed files. A startup pass, a few
//! minutes after launch, covers saves that changed while Hydra wasn't watching:
//! games played before this shipped, or outside Hydra.
//!
//! What it costs the user's PC:
//! - Any other game stops at a lookup of its library row in the parser list.
//! - One low-priority worker thread runs one game at a time, and nothing
//!   while a game is running: games queued then wait until no game runs.
//! - Save files whose paths, sizes and modification times match the last run
//!   are not read again; a parser reads only the files it needs.
//! - Saves encrypted with the player's account id (Resident Evil Requiem,
//!   PRAGMATA, Onimusha) that come without one, as Steam emulator saves do,
//!   make the parser search for it on the worker thread, which can take
//!   minutes. The ids it finds are kept locally (keys::SAVE_STATS_ACCOUNTS,
//!   never sent) and tried first next time, so the search runs once per
//!   install. A save no account opens (an Epic copy of Onimusha) leaves a key
//!   fingerprint instead (keys::SAVE_STATS_KEYLESS, never sent), so its
//!   fruitless search is not run again after every session.
//! - A document equal to the last one sent is not sent again.
//! - A document the API refused is not read again until the files change or
//!   Hydra updates.
//!
//! Games are matched by their library row (hydra_save_stats::find_game_for):
//! a Steam game by its app id, an Epic copy by the Steam game the catalogue
//! links it to, else an Epic or custom game by its exact title.
//!
//! Each run also keeps a short summary of what it read
//! (hydra_save_stats::overview) under keys::SAVE_STATS_OVERVIEW, sent or
//! not, and the game page shows it (game/progress.rs): the page never reads
//! save files itself. Custom games are read for that summary only; the API
//! doesn't have them.

use std::sync::OnceLock;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{App, AppContext, Entity, Global};
use hydra_cloud_save::ctx::Ctx;
use hydra_cloud_save::model::GameId;
use hydra_cloud_save::save_files::{LocalSaveFile, local_save_files};
use hydra_cloud_save::util::sha256_hex;
use hydra_core::api::{ApiError, HydraApi, Options};
use hydra_core::api_gate::{self, Priority};
use hydra_core::config;
use hydra_db::{Db, keys};
use hydra_save_stats::overview::{self, Overview};
use hydra_save_stats::{FileContent, GameIdentity, GameStats, SaveFile};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{app, ui_thread};

/// The API feature flag that turns uploads on.
const FEATURE: &str = "SAVE_STATS";
/// The startup pass waits for the launch's own work (library sync,
/// prefetches) to settle.
const STARTUP_DELAY: Duration = Duration::from_secs(180);
/// Between two games of the startup pass, so their reads don't come in one
/// burst.
const PAUSE_BETWEEN_GAMES: Duration = Duration::from_secs(5);
/// How often queued games are tried again while a game is running.
const RETRY_WHILE_PLAYING: Duration = Duration::from_secs(60);
/// The document fails the game's contract on the API: an edited save, or a
/// contract the API doesn't have yet.
const BAD_REQUEST: u16 = 400;
/// The game isn't in the user's library on the API.
const NOT_FOUND: u16 = 404;
/// The document is larger than the API takes.
const PAYLOAD_TOO_LARGE: u16 = 413;

enum Job {
    Closed(GameId),
    Startup,
}

static QUEUE: OnceLock<Sender<Job>> = OnceLock::new();

/// What a run kept for the game page, under keys::SAVE_STATS_OVERVIEW.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProgress {
    /// The fingerprint of the save files it was read from.
    pub files: String,
    /// The overview::VERSION that built it.
    pub version: u32,
    pub read_at_ms: i64,
    /// The parser's slug; `None` when the files gave no stats.
    #[serde(default)]
    pub game: Option<String>,
    /// `None` when the files gave nothing to show.
    #[serde(default)]
    pub overview: Option<Overview>,
}

/// Bumped on the UI thread when a run changes a game's summary.
#[derive(Default)]
pub struct ProgressUpdates {
    pub revision: u64,
    /// The "shop:objectId" whose summary changed last.
    pub last: Option<String>,
}

struct UpdatesGlobal(Entity<ProgressUpdates>);

impl Global for UpdatesGlobal {}

pub fn updates(cx: &App) -> Option<Entity<ProgressUpdates>> {
    cx.try_global::<UpdatesGlobal>().map(|g| g.0.clone())
}

/// The newest summary with something to show among these library rows
/// ("shop:objectId"): the copies one game page stands for. Reads the
/// database; call it off the UI thread.
pub fn progress(db: &Db, games: &[String]) -> Option<SaveProgress> {
    games
        .iter()
        .filter_map(|key| db.get_in::<SaveProgress>(keys::SAVE_STATS_OVERVIEW, key))
        .filter(|progress| progress.overview.as_ref().is_some_and(|o| !o.is_empty()))
        .max_by_key(|progress| progress.read_at_ms)
}

pub fn init(cx: &mut App) {
    let entity = cx.new(|_| ProgressUpdates::default());
    cx.set_global(UpdatesGlobal(entity));
    let (sender, receiver) = mpsc::channel();
    if QUEUE.set(sender.clone()).is_err() {
        return;
    }
    let (db, api) = (app::db(), app::api());
    let spawned = std::thread::Builder::new()
        .name("save-stats".into())
        .spawn(move || {
            lower_priority();
            let mut pending: Vec<GameId> = Vec::new();
            loop {
                let job = if pending.is_empty() {
                    receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else {
                    receiver.recv_timeout(RETRY_WHILE_PLAYING)
                };
                match job {
                    Ok(Job::Closed(game)) => queue_game(&mut pending, game),
                    Ok(Job::Startup) => {
                        for game in supported_library_games(&db) {
                            queue_game(&mut pending, game);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                run(&db, &api, &mut pending);
            }
        });
    if let Err(error) = spawned {
        log::error!("Could not start the save stats worker: {error}");
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(STARTUP_DELAY);
        let _ = sender.send(Job::Startup);
    });
}

/// A game closed and its post-exit cloud save sync is done (called on that
/// sync's thread).
pub fn after_exit(game: &GameId) {
    if parser_for(&app::db(), game).is_none() {
        return;
    }
    if let Some(queue) = QUEUE.get() {
        let _ = queue.send(Job::Closed(game.clone()));
    }
}

fn queue_game(pending: &mut Vec<GameId>, game: GameId) {
    if !pending.contains(&game) {
        pending.push(game);
    }
}

/// Sends the queued games in order. While a game is running they stay
/// queued; when uploads can't run at all, the queue is dropped (the next
/// close or startup queues them again).
fn run(db: &Db, api: &HydraApi, pending: &mut Vec<GameId>) {
    let skipped = if hydra_core::test_mode::account_writes_blocked() {
        Some("test mode blocks account writes")
    } else if !feature_enabled(db) {
        Some("the SAVE_STATS feature is off")
    } else if !api.is_logged_in() {
        Some("signed out")
    } else {
        None
    };
    if let Some(reason) = skipped {
        log::debug!("Save stats skipped: {reason}");
        pending.clear();
        return;
    }
    if game_running() {
        log::debug!("Save stats waiting: a game is running");
        return;
    }
    let Some(ctx) = hydra_cloud_save::ctx::try_ctx() else {
        log::warn!("Save stats skipped: no cloud save context");
        pending.clear();
        return;
    };
    api_gate::with_priority(Priority::Background, || {
        while !pending.is_empty() {
            if game_running() || !api.is_logged_in() {
                return;
            }
            let game = pending.remove(0);
            if send_if_changed(&ctx, api, &game) && !pending.is_empty() {
                std::thread::sleep(PAUSE_BETWEEN_GAMES);
            }
        }
    });
}

/// Reads the game's saves when they changed since the last run, and sends
/// the document when it changed too. Returns whether any file was read.
fn send_if_changed(ctx: &Ctx, api: &HydraApi, game: &GameId) -> bool {
    let Some(parser) = parser_for(&ctx.db, game) else {
        return false;
    };
    // The run belongs to the account signed in now: a sign-out or account
    // switch while it reads stops it before it sends or records anything.
    let generation = api.auth_generation();
    let user_id = match ctx.user_id() {
        Ok(user_id) => user_id,
        Err(error) => {
            log::warn!(
                "Save stats skipped for {}:{}: {error}",
                game.shop,
                game.object_id
            );
            return false;
        }
    };
    let files = match local_save_files(ctx, game) {
        Ok(files) if !files.is_empty() => files,
        Ok(_) => {
            log::info!("No save files found for {}:{}", game.shop, game.object_id);
            forget_progress(&ctx.db, game);
            return false;
        }
        Err(error) => {
            log::warn!(
                "Could not list the save files of {}:{}: {error}",
                game.shop,
                game.object_id
            );
            return false;
        }
    };
    let record_key = format!("{user_id}:{}:{}", game.shop, game.object_id);
    // The last run, under keys::SAVE_STATS_SENT: `files`, the fingerprint
    // of the save files it read, `document`, the hash of the document the
    // API has (if any), `neoVersion`, the build that ran it, and `refused`,
    // whether the API refused its document.
    let last: Option<Value> = ctx.db.get_in(keys::SAVE_STATS_SENT, &record_key);
    let last_text = |key: &str| {
        last.as_ref()
            .and_then(|last| last.get(key))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let fingerprint = files_fingerprint(parser.contract_version, &files);
    let last_version = last_text("neoVersion");
    let last_refused = last
        .as_ref()
        .and_then(|last| last.get("refused"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // A newer build reads a refused document again: its parser may have changed.
    // Runs from before `neoVersion` don't say whether they were refused, so
    // those without a document on the API count as refused.
    let retry = last_version.as_deref() != Some(config::app_version())
        && (last_refused || (last_version.is_none() && last_text("document").is_none()));
    // The page's summary is built again when a newer build summarizes
    // differently, or was never built (runs from before it existed).
    let progress_current = ctx
        .db
        .get_in::<SaveProgress>(keys::SAVE_STATS_OVERVIEW, &progress_key(game))
        .is_some_and(|kept| kept.files == fingerprint && kept.version == overview::VERSION);
    if last_text("files").as_deref() == Some(fingerprint.as_str()) && !retry && progress_current {
        log::debug!(
            "The save files of {}:{} have not changed",
            game.shop,
            game.object_id
        );
        return false;
    }
    let last_document = last_text("document");
    let save = |document: Option<String>, refused: bool| {
        if !api.is_generation_current(generation) {
            return;
        }
        let run = json!({
            "files": fingerprint,
            "document": document,
            "neoVersion": config::app_version(),
            "refused": refused,
        });
        if let Err(error) = ctx.db.put_in(keys::SAVE_STATS_SENT, &record_key, &run) {
            log::warn!("Could not store the save stats run: {error}");
        }
    };

    // A file another program holds open (the game, an antivirus, a sync
    // tool) can't be read now; the run is not recorded, so it is tried again.
    let unreadable = files
        .iter()
        .any(|file| std::fs::File::open(&file.absolute_path).is_err());
    let save_files: Vec<SaveFile> = files
        .into_iter()
        .map(|file| SaveFile {
            raw_path: file.raw_path,
            relative_path: file.relative_path,
            size: file.size,
            modified_at_ms: file.modified_at_ms,
            store_user_id: file.store_user_id,
            content: FileContent::Path(file.absolute_path),
        })
        .collect();
    let accounts_key = user_id.to_string();
    let account_hints: Vec<u64> = ctx
        .db
        .get_in(keys::SAVE_STATS_ACCOUNTS, &accounts_key)
        .unwrap_or_default();
    let keyless_hints: Vec<u64> = ctx
        .db
        .get_in(keys::SAVE_STATS_KEYLESS, &accounts_key)
        .unwrap_or_default();
    let parsed = hydra_save_stats::parse_with_accounts(
        &game.shop,
        &game.object_id,
        &save_files,
        &account_hints,
        &keyless_hints,
    );
    remember(
        &ctx.db,
        keys::SAVE_STATS_ACCOUNTS,
        &accounts_key,
        &account_hints,
        &parsed.accounts,
        hydra_save_stats::MAX_ACCOUNT_HINTS,
    );
    remember(
        &ctx.db,
        keys::SAVE_STATS_KEYLESS,
        &accounts_key,
        &keyless_hints,
        &parsed.keyless,
        hydra_save_stats::MAX_KEYLESS_HINTS,
    );
    if !unreadable {
        keep_progress(&ctx.db, game, &fingerprint, parsed.stats.as_ref());
    }
    let Some(stats) = parsed.stats else {
        log::info!(
            "The save files of {}:{} gave no save stats ({} files)",
            game.shop,
            game.object_id,
            save_files.len()
        );
        if !unreadable {
            save(last_document, false);
        }
        return true;
    };
    // The API has no custom games: their stats are for the page only.
    if game.shop == "custom" {
        if !unreadable {
            save(None, false);
        }
        return true;
    }
    let Ok(body) = serde_json::to_value(&stats) else {
        return true;
    };
    let document = sha256_hex(&body.to_string());
    if last_document.as_deref() == Some(document.as_str()) {
        save(last_document, false);
        return true;
    }

    if !api.is_generation_current(generation) {
        log::info!(
            "Save stats of {}:{} dropped: the account changed",
            game.shop,
            game.object_id
        );
        return true;
    }
    let path = format!("/profile/games/{}/{}/save-stats", game.shop, game.object_id);
    match api.put_gzip(&path, &body, Options::default()) {
        Ok(_) => {
            log::info!(
                "Sent the save stats of {}:{} ({})",
                game.shop,
                game.object_id,
                stats.game
            );
            save(Some(document), false);
        }
        // Refused: tried again when the files change or Hydra updates.
        Err(ApiError::Status {
            status: status @ (BAD_REQUEST | NOT_FOUND | PAYLOAD_TOO_LARGE),
            ..
        }) => {
            log::warn!(
                "The API refused the save stats of {}:{} ({status})",
                game.shop,
                game.object_id
            );
            save(last_document, true);
        }
        // Offline, rate limited, signed out, a server error: tried again on
        // the next close or startup.
        Err(error) => {
            log::warn!(
                "Could not send the save stats of {}:{}: {error}",
                game.shop,
                game.object_id
            );
        }
    }
    true
}

/// The game's parser, matched with what its library row knows: the
/// catalogue's Steam game and the title.
fn parser_for(db: &Db, game: &GameId) -> Option<&'static hydra_save_stats::Game> {
    let record: Option<Value> = db.get_in(keys::GAMES, &progress_key(game));
    parser_for_record(&game.shop, &game.object_id, record.as_ref())
}

fn parser_for_record(
    shop: &str,
    object_id: &str,
    record: Option<&Value>,
) -> Option<&'static hydra_save_stats::Game> {
    hydra_save_stats::find_game_for(&GameIdentity::from_library_row(shop, object_id, record))
}

fn progress_key(game: &GameId) -> String {
    keys::game(&game.shop, &game.object_id)
}

/// Keeps the summary of what a run read for the game page, and tells an
/// open page when it changed.
fn keep_progress(db: &Db, game: &GameId, files: &str, stats: Option<&GameStats>) {
    let key = progress_key(game);
    let summary = stats
        .map(|stats| overview::overview(&stats.data))
        .filter(|summary| !summary.is_empty());
    let changed = db
        .get_in::<SaveProgress>(keys::SAVE_STATS_OVERVIEW, &key)
        .is_none_or(|kept| kept.overview != summary);
    let read_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default();
    let progress = SaveProgress {
        files: files.to_string(),
        version: overview::VERSION,
        read_at_ms,
        game: stats.map(|stats| stats.game.to_string()),
        overview: summary,
    };
    if let Err(error) = db.put_in(keys::SAVE_STATS_OVERVIEW, &key, &progress) {
        log::warn!("Could not store the save progress of {key}: {error}");
        return;
    }
    if changed {
        announce(key);
    }
}

/// The game's saves are gone: its page shows no summary.
fn forget_progress(db: &Db, game: &GameId) {
    let key = progress_key(game);
    if db
        .get_in::<SaveProgress>(keys::SAVE_STATS_OVERVIEW, &key)
        .is_none()
    {
        return;
    }
    if let Err(error) = db.delete_in(keys::SAVE_STATS_OVERVIEW, &key) {
        log::warn!("Could not remove the save progress of {key}: {error}");
        return;
    }
    announce(key);
}

fn announce(key: String) {
    ui_thread::invoke(move |cx| {
        if let Some(updates) = updates(cx) {
            updates.update(cx, |updates, cx| {
                updates.revision += 1;
                updates.last = Some(key);
                cx.notify();
            });
        }
    });
}

/// Account ids kept as parser hints.
/// Puts what the parser just found (account ids that opened a save, or key
/// fingerprints no account opens) first in the user's hints under
/// `sublevel`, so the next run uses them before it searches. Decryption
/// inputs: not logged, not sent.
fn remember(db: &Db, sublevel: &str, key: &str, hints: &[u64], found: &[u64], max: usize) {
    if found.is_empty() {
        return;
    }
    let mut kept: Vec<u64> = found.to_vec();
    for value in hints {
        if !kept.contains(value) {
            kept.push(*value);
        }
    }
    kept.truncate(max);
    if kept != hints
        && let Err(error) = db.put_in(sublevel, key, &kept)
    {
        log::warn!("Could not store the save stats parser hints: {error}");
    }
}

fn files_fingerprint(contract_version: u32, files: &[LocalSaveFile]) -> String {
    let mut lines: Vec<String> = files
        .iter()
        .map(|file| {
            format!(
                "{}\0{}\0{}\0{}",
                file.raw_path,
                file.relative_path,
                file.size,
                file.modified_at_ms.unwrap_or_default()
            )
        })
        .collect();
    lines.sort();
    sha256_hex(&format!("{contract_version}\n{}", lines.join("\n")))
}

/// The flags `GET /features` returned last (features.rs keeps them in the
/// renderer's localStorage, readable from any thread).
fn feature_enabled(db: &Db) -> bool {
    db.get_in::<String>(keys::LOCAL_STORAGE, "features")
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .is_some_and(|names| names.iter().any(|name| name == FEATURE))
}

fn game_running() -> bool {
    !super::games::running_keys().is_empty()
}

/// The library's games that have a parser.
fn supported_library_games(db: &Db) -> Vec<GameId> {
    let mut games: Vec<GameId> = db
        .values::<Value>(keys::GAMES)
        .unwrap_or_default()
        .iter()
        .filter(|game| game.get("isDeleted").and_then(Value::as_bool) != Some(true))
        .filter_map(|game| {
            let shop = game.get("shop")?.as_str()?;
            let object_id = game.get("objectId")?.as_str()?;
            parser_for_record(shop, object_id, Some(game))?;
            Some(GameId::new(shop, object_id))
        })
        .collect();
    games.sort_by(|a, b| (&a.shop, &a.object_id).cmp(&(&b.shop, &b.object_id)));
    games.dedup();
    games
}

/// Lowers this thread's priority, so the parsers never compete with a game,
/// a download or the UI. Windows gets the CPU priority only, not background
/// mode (`THREAD_MODE_BACKGROUND_BEGIN`, which lowers disk priority too): a
/// precaution against Kaspersky's behavior detection (LBX-1723).
fn lower_priority() {
    #[cfg(windows)]
    // SAFETY: changes the priority of the calling thread only.
    unsafe {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
        };
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
    }
    #[cfg(target_os = "linux")]
    // SAFETY: both calls change the calling thread only (Linux applies
    // setpriority to a thread id, and ioprio_set with id 0 to the caller).
    unsafe {
        const IOPRIO_WHO_PROCESS: libc::c_long = 1;
        const IOPRIO_CLASS_IDLE: libc::c_long = 3;
        const IOPRIO_CLASS_SHIFT: libc::c_long = 13;
        let thread_id = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, thread_id, 19);
        libc::syscall(
            libc::SYS_ioprio_set,
            IOPRIO_WHO_PROCESS,
            0 as libc::c_long,
            IOPRIO_CLASS_IDLE << IOPRIO_CLASS_SHIFT,
        );
    }
}
