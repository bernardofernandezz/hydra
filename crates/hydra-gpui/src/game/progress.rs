//! The sidebar's Progress section: what the save stats worker read from the
//! game's local saves (services/save_stats.rs), as the game-independent
//! summary hydra_save_stats::overview builds. The page never reads save
//! files: it shows the summary the worker kept, and follows its updates.
//!
//! The section is left out while the SAVE_STATS flag is off, and when the
//! game has no parser, no saves, or nothing to show.
//!
//! - a line with the save's name, its play time and how many saves there are,
//! - the headline numbers, a label and a value per row,
//! - the meters, a label, `done / total` (or a percentage) and a bar,
//! - the lists, a label with its count and the first names.

use std::time::Instant;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    Styled, div, px,
};
use hydra_save_stats::overview::{Meter, Overview, StatValue};

use super::GamePage;
use crate::services::save_stats;
use crate::theme::{self, hex};

/// The API flag the worker follows; the section follows it too.
const FEATURE: &str = "SAVE_STATS";
/// Names shown per list before "and N more".
const LIST_ITEMS: usize = 8;

impl GamePage {
    /// The library rows this page stands for: the route and every copy.
    fn progress_keys(&self) -> Vec<String> {
        let mut keys = vec![hydra_db::keys::game(
            &self.route.shop,
            &self.route.object_id,
        )];
        if let Some(entry) = &self.entry {
            for member in &entry.members {
                let key = member.identity_key();
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        keys
    }

    /// Reads the kept summary off the UI thread, and again whenever the
    /// worker changes one of this page's games.
    pub(super) fn watch_save_progress(&mut self, cx: &mut Context<Self>) {
        self.fetch_save_progress(cx);
        if let Some(updates) = save_stats::updates(cx) {
            cx.observe(&updates, |page: &mut GamePage, updates, cx| {
                let ours = updates
                    .read(cx)
                    .last
                    .as_ref()
                    .is_some_and(|key| page.progress_keys().contains(key));
                if ours {
                    page.fetch_save_progress(cx);
                }
            })
            .detach();
        }
    }

    fn fetch_save_progress(&mut self, cx: &mut Context<Self>) {
        let keys = self.progress_keys();
        let db = crate::app::db();
        let weak = cx.entity().downgrade();
        crate::ui_thread::spawn(
            "game-save-progress",
            move || save_stats::progress(&db, &keys).and_then(|progress| progress.overview),
            move |overview, cx| {
                let _ = weak.update(cx, |page, cx| {
                    if page.save_progress != overview {
                        page.save_progress = overview;
                        page.lazy.invalidate();
                        cx.notify();
                    }
                });
            },
        );
    }

    pub(super) fn render_save_progress(
        &mut self,
        now: Instant,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !crate::services::features::enabled(FEATURE) {
            return None;
        }
        let overview = self.save_progress.as_ref().filter(|o| !o.is_empty())?;
        let content = progress_content(overview);
        Some(self.section(
            "progress",
            self.tr("game_details.save_progress"),
            now,
            content,
            cx,
        ))
    }
}

fn progress_content(overview: &Overview) -> AnyElement {
    let i18n = crate::app::i18n();
    let mut parts: Vec<AnyElement> = Vec::new();

    let mut about: Vec<String> = Vec::new();
    if let Some(name) = &overview.save_name {
        about.push(name.clone());
    }
    if let Some(seconds) = overview.play_time_seconds.filter(|s| *s > 0) {
        about.push(i18n.t_with(
            "game_details.play_time",
            &[("amount", play_time(seconds).into())],
        ));
    }
    if overview.saves > 1 {
        about.push(i18n.t_count(
            "game_details.save_progress_saves",
            overview.saves as f64,
            &[("count", i18n.format_number(overview.saves as f64).into())],
        ));
    }
    if !about.is_empty() {
        parts.push(
            div()
                .text_size(px(theme::SMALL_SIZE))
                .text_color(hex(theme::BODY))
                .child(about.join(" · "))
                .into_any_element(),
        );
    }

    if !overview.stats.is_empty() {
        parts.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(overview.stats.iter().map(|stat| {
                    let value = match &stat.value {
                        StatValue::Number(number) => number_text(*number),
                        StatValue::Text(text) => text.clone(),
                    };
                    row(&stat.label, value)
                }))
                .into_any_element(),
        );
    }

    if !overview.meters.is_empty() {
        parts.push(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(
                    overview
                        .meters
                        .iter()
                        .enumerate()
                        .map(|(index, meter)| meter_row(index, meter)),
                )
                .into_any_element(),
        );
    }

    for list in &overview.lists {
        let shown = list
            .items
            .iter()
            .take(LIST_ITEMS)
            .cloned()
            .collect::<Vec<_>>();
        let mut text = shown.join(", ");
        let more = list.total.saturating_sub(shown.len());
        if more > 0 {
            text.push(' ');
            text.push_str(&i18n.t_with(
                "game_details.save_progress_more",
                &[("count", i18n.format_number(more as f64).into())],
            ));
        }
        parts.push(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(row(&list.label, i18n.format_number(list.total as f64)))
                .child(
                    div()
                        .text_size(px(theme::SMALL_SIZE))
                        .text_color(hex(theme::BODY))
                        .child(text),
                )
                .into_any_element(),
        );
    }

    div()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .children(parts)
        .into_any_element()
}

/// A label and its value, as the Stats section draws them.
fn row(label: &str, value: String) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .min_w_0()
                .text_size(px(theme::SMALL_SIZE))
                .font_weight(FontWeight::BOLD)
                .text_color(hex(theme::BODY))
                .child(SharedString::from(label.to_string())),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(theme::BODY_SIZE))
                .text_color(hex(theme::MUTED))
                .child(value),
        )
}

fn meter_row(index: usize, meter: &Meter) -> AnyElement {
    let i18n = crate::app::i18n();
    let fraction = (meter.done / meter.total) as f32;
    let value = if meter.percent {
        format!("{}%", number_text(meter.done))
    } else {
        format!(
            "{} / {}",
            i18n.format_number(meter.done),
            i18n.format_number(meter.total)
        )
    };
    div()
        .id(("save-progress-meter", index))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(row(&meter.label, value))
        .child(crate::pages::achievements::progress_bar(
            6.0,
            fraction,
            meter.done >= meter.total,
            false,
        ))
        .into_any_element()
}

/// A number with at most one decimal, in the user's locale.
fn number_text(number: f64) -> String {
    crate::app::i18n().format_number((number * 10.0).round() / 10.0)
}

/// Minutes under two hours, else hours, like the hero's play time.
fn play_time(seconds: u64) -> String {
    let i18n = crate::app::i18n();
    let minutes = seconds as f64 / 60.0;
    if minutes < 120.0 {
        i18n.t_with(
            "game_details.amount_minutes",
            &[("amount", format!("{minutes:.0}").into())],
        )
    } else {
        i18n.t_with(
            "game_details.amount_hours",
            &[(
                "amount",
                i18n.format_number((minutes / 60.0).round()).into(),
            )],
        )
    }
}
