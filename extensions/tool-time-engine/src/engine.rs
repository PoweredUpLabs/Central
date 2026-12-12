//! Tempo's plan engine: the rules for today's queue as plain functions.
//!
//! No host, vault or clock types: every function takes the items, the times it
//! needs (`now_ms`, `day_end_ms` for local midnight) and returns the list of
//! [`Change`]s to write back. The plugin glue reads tasks into [`Item`]s, calls a
//! function here and writes the changes as Start date, End date and Done. Parent
//! design: CNTRL-F-049 decisions 10 to 13 and 21 (issue #231), built under #320.
//!
//! Rules:
//! - A task's length is End minus Start, or 30 minutes when End is empty.
//! - Fixed items (Time blocks, later calendar events) are shown but never moved.
//! - A move that would overlap pushes later movable tasks down in order, flowing
//!   past fixed items.
//! - A task pushed past local midnight loses its start (back to Unscheduled).
//! - Done early leaves the gap: the engine never pulls tasks earlier by itself.

use std::collections::BTreeMap;

use crate::{auto_schedule, TimelineBlock, UnscheduledTask};

/// One minute in milliseconds.
pub const MINUTE_MS: i64 = 60_000;
/// One day in milliseconds.
pub const DAY_MS: i64 = 24 * 60 * MINUTE_MS;
/// Length used when a task has no End.
pub const DEFAULT_LENGTH_MS: i64 = 30 * MINUTE_MS;

/// The existing Priority property's values, highest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Priority {
    High,
    #[default]
    Medium,
    Low,
}

/// One scheduled item of today's plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub start_ms: i64,
    /// `None` means "30 minutes from start".
    pub end_ms: Option<i64>,
    /// Fixed items are never moved (not a queue type).
    pub fixed: bool,
    pub priority: Priority,
    pub done: bool,
}

impl Item {
    /// A movable queue task.
    pub fn task(id: &str, start_ms: i64, end_ms: i64) -> Self {
        Self {
            id: id.to_string(),
            start_ms,
            end_ms: Some(end_ms),
            fixed: false,
            priority: Priority::Medium,
            done: false,
        }
    }

    /// A fixed item, such as a Time block.
    pub fn fixed(id: &str, start_ms: i64, end_ms: i64) -> Self {
        Self {
            fixed: true,
            ..Self::task(id, start_ms, end_ms)
        }
    }

    pub fn end(&self) -> i64 {
        self.end_ms.unwrap_or(self.start_ms + DEFAULT_LENGTH_MS)
    }

    pub fn length_ms(&self) -> i64 {
        (self.end() - self.start_ms).max(0)
    }

    fn holds(&self, at_ms: i64) -> bool {
        self.start_ms <= at_ms && at_ms < self.end()
    }

    fn movable(&self) -> bool {
        !self.fixed && !self.done
    }
}

/// A write for one task. `start_ms: None` (with `end_ms: None`) clears both
/// dates: the task no longer fits today and goes back to Unscheduled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub id: String,
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
    pub done: bool,
}

/// What the widget shows: the current task, time left or time until it starts,
/// and the next one up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Now {
    pub current: String,
    /// Time left when `now` is inside the current task's span.
    pub left_ms: Option<i64>,
    /// Time until it starts when nothing holds `now`.
    pub starts_in_ms: Option<i64>,
    pub next_up: Option<String>,
}

/// Movable, not-done items ordered by start, then id.
fn queue(items: &[Item]) -> Vec<&Item> {
    let mut queue: Vec<&Item> = items.iter().filter(|item| item.movable()).collect();
    queue.sort_by(|a, b| a.start_ms.cmp(&b.start_ms).then(a.id.cmp(&b.id)));
    queue
}

/// The current task: the queue task whose span holds `now_ms`, otherwise the
/// next one to start. `None` when nothing is left today.
pub fn current(items: &[Item], now_ms: i64) -> Option<Now> {
    let queue = queue(items);
    let index = queue
        .iter()
        .position(|item| item.holds(now_ms))
        .or_else(|| queue.iter().position(|item| item.start_ms > now_ms))?;
    let item = queue[index];
    let running = item.holds(now_ms);
    Some(Now {
        current: item.id.clone(),
        left_ms: running.then(|| item.end() - now_ms),
        starts_in_ms: (!running).then(|| item.start_ms - now_ms),
        next_up: queue.get(index + 1).map(|next| next.id.clone()),
    })
}

/// Working copy of the plan: new spans by id, `None` once unscheduled.
struct Plan<'a> {
    items: &'a [Item],
    spans: BTreeMap<String, Option<(i64, i64)>>,
    done: BTreeMap<String, bool>,
    day_end_ms: i64,
}

impl<'a> Plan<'a> {
    fn new(items: &'a [Item], day_end_ms: i64) -> Self {
        Self {
            items,
            spans: items
                .iter()
                .map(|item| (item.id.clone(), Some((item.start_ms, item.end()))))
                .collect(),
            done: items
                .iter()
                .map(|item| (item.id.clone(), item.done))
                .collect(),
            day_end_ms,
        }
    }

    fn item(&self, id: &str) -> Option<&'a Item> {
        self.items.iter().find(|item| item.id == id)
    }

    fn span(&self, id: &str) -> Option<(i64, i64)> {
        self.spans.get(id).copied().flatten()
    }

    fn fixed_spans(&self) -> Vec<(i64, i64)> {
        let mut spans: Vec<(i64, i64)> = self
            .items
            .iter()
            .filter(|item| item.fixed)
            .map(|item| (item.start_ms, item.end()))
            .collect();
        spans.sort();
        spans
    }

    /// The earliest start at or after `from` where `length` fits without
    /// overlapping a fixed item.
    fn flow_past_fixed(&self, from: i64, length: i64) -> i64 {
        let mut start = from;
        loop {
            let clash = self
                .fixed_spans()
                .into_iter()
                .find(|&(fs, fe)| fs < start + length && start < fe);
            match clash {
                Some((_, fe)) => start = fe,
                None => return start,
            }
        }
    }

    /// Place `id` at `start` (flowing past fixed items), keeping `length`.
    /// Returns the new end, or `None` if it no longer fits today.
    fn place(&mut self, id: &str, start: i64, length: i64) -> Option<i64> {
        let start = self.flow_past_fixed(start, length);
        if start + length > self.day_end_ms {
            self.spans.insert(id.to_string(), None);
            return None;
        }
        self.spans
            .insert(id.to_string(), Some((start, start + length)));
        Some(start + length)
    }

    /// Push the movable tasks in `order` down from `cursor` so none overlaps the
    /// one before. A task that already starts after the cursor stays put.
    fn push_from(&mut self, mut cursor: i64, order: &[String]) {
        for id in order {
            let Some((start, end)) = self.span(id) else {
                continue;
            };
            if start >= cursor {
                cursor = end;
                continue;
            }
            if let Some(end) = self.place(id, cursor, end - start) {
                cursor = end;
            }
        }
    }

    /// Movable tasks other than `except`, not done, that start at or after
    /// `from_start` or still run past `overlapping_end`, in start order.
    fn later_movable(&self, except: &str, from_start: i64) -> Vec<String> {
        let mut later: Vec<(i64, String)> = self
            .items
            .iter()
            .filter(|item| item.movable() && item.id != except && !self.done[&item.id])
            .filter_map(|item| {
                let (start, end) = self.span(&item.id)?;
                (start >= from_start || end > from_start).then(|| (start, item.id.clone()))
            })
            .collect();
        later.sort();
        later.into_iter().map(|(_, id)| id).collect()
    }

    fn changes(&self) -> Vec<Change> {
        let mut changes = Vec::new();
        for item in self.items {
            let span = self.span(&item.id);
            let done = self.done[&item.id];
            let moved = span != Some((item.start_ms, item.end()));
            if moved || done != item.done {
                changes.push(Change {
                    id: item.id.clone(),
                    start_ms: span.map(|(start, _)| start),
                    end_ms: span.map(|(_, end)| end),
                    done,
                });
            }
        }
        changes
    }
}

/// How many changes unschedule a task ("2 tasks no longer fit today").
pub fn no_longer_fit(changes: &[Change]) -> usize {
    changes
        .iter()
        .filter(|change| change.start_ms.is_none())
        .count()
}

/// Play: move `id` to now, keeping its length, and push later tasks.
pub fn play(items: &[Item], id: &str, now_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let mut plan = Plan::new(items, day_end_ms);
    let Some(item) = plan.item(id).filter(|item| item.movable()) else {
        return Vec::new();
    };
    let later = plan.later_movable(id, now_ms);
    if let Some(end) = plan.place(id, now_ms, item.length_ms()) {
        plan.push_from(end, &later);
    }
    plan.changes()
}

/// More time: add `extra_ms` to `id`'s end and push later tasks.
pub fn extend(items: &[Item], id: &str, extra_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let mut plan = Plan::new(items, day_end_ms);
    let Some(item) = plan.item(id).filter(|item| item.movable()) else {
        return Vec::new();
    };
    let later = plan.later_movable(id, item.end());
    let new_end = item.end() + extra_ms;
    plan.spans
        .insert(id.to_string(), Some((item.start_ms, new_end)));
    plan.push_from(new_end, &later);
    plan.changes()
}

/// Resume after a pause: `id`'s end and every later movable task move later by
/// the paused time, flowing past fixed items.
pub fn resume(
    items: &[Item],
    id: &str,
    paused_since_ms: i64,
    now_ms: i64,
    day_end_ms: i64,
) -> Vec<Change> {
    let paused = (now_ms - paused_since_ms).max(0);
    if paused == 0 {
        return Vec::new();
    }
    let mut plan = Plan::new(items, day_end_ms);
    let Some(item) = plan.item(id).filter(|item| item.movable()) else {
        return Vec::new();
    };
    let later = plan.later_movable(id, item.end());
    let new_end = item.end() + paused;
    plan.spans
        .insert(id.to_string(), Some((item.start_ms, new_end)));
    let mut cursor = new_end;
    for other in later {
        let Some((start, end)) = plan.span(&other) else {
            continue;
        };
        if let Some(end) = plan.place(&other, (start + paused).max(cursor), end - start) {
            cursor = end;
        }
    }
    plan.changes()
}

/// Done: tick Done and set End to now. Later tasks keep their times (the gap
/// stays); use [`start_next_now`] for "Start next now".
pub fn done(items: &[Item], id: &str, now_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let mut plan = Plan::new(items, day_end_ms);
    let Some(item) = plan.item(id).filter(|item| !item.fixed) else {
        return Vec::new();
    };
    let start = item.start_ms.min(now_ms);
    plan.spans.insert(id.to_string(), Some((start, now_ms)));
    plan.done.insert(id.to_string(), true);
    plan.changes()
}

/// "Start next now": move the next queue task to now and push later tasks.
pub fn start_next_now(items: &[Item], now_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let next = queue(items)
        .into_iter()
        .find(|item| item.start_ms >= now_ms)
        .map(|item| item.id.clone());
    match next {
        Some(id) => play(items, &id, now_ms, day_end_ms),
        None => Vec::new(),
    }
}

/// Skip: move `id` after the last queue task today, keeping its length. Tasks
/// before it are not pulled earlier.
pub fn skip(items: &[Item], id: &str, day_end_ms: i64) -> Vec<Change> {
    let mut plan = Plan::new(items, day_end_ms);
    let Some(item) = plan.item(id).filter(|item| item.movable()) else {
        return Vec::new();
    };
    let last_end = queue(items)
        .into_iter()
        .filter(|other| other.id != id)
        .map(Item::end)
        .max();
    if let Some(last_end) = last_end {
        plan.place(id, last_end.max(item.end()), item.length_ms());
    }
    plan.changes()
}

/// Reorder: lay out the movable tasks in `order` one after another, keeping each
/// length and flowing past fixed items. The layout starts at the earliest start
/// among them, or at now when none of them is running yet and now is later.
pub fn reorder(items: &[Item], order: &[String], now_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let mut plan = Plan::new(items, day_end_ms);
    let listed: Vec<&Item> = order
        .iter()
        .filter_map(|id| plan.item(id))
        .filter(|item| item.movable())
        .collect();
    let Some(earliest) = listed.iter().map(|item| item.start_ms).min() else {
        return Vec::new();
    };
    let running = listed.iter().any(|item| item.holds(now_ms));
    let mut cursor = if running {
        earliest
    } else {
        earliest.max(now_ms)
    };
    for item in listed {
        if let Some(end) = plan.place(&item.id, cursor, item.length_ms()) {
            cursor = end;
        }
    }
    plan.changes()
}

/// Sort by priority: High, Medium, Low, keeping the current order within each,
/// then lay out as [`reorder`] does.
pub fn sort_by_priority(items: &[Item], now_ms: i64, day_end_ms: i64) -> Vec<Change> {
    let mut queue = queue(items);
    queue.sort_by_key(|item| item.priority);
    let order: Vec<String> = queue.into_iter().map(|item| item.id.clone()).collect();
    reorder(items, &order, now_ms, day_end_ms)
}

/// A queue-type task with no Start yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unscheduled {
    pub id: String,
    pub name: String,
    pub priority: Priority,
    /// `None` means 30 minutes.
    pub length_ms: Option<i64>,
}

/// Fit unscheduled tasks into today's free time after now, by Priority then
/// name, using the existing `auto_schedule`. Tasks that don't fit are left out.
pub fn fit_unscheduled(
    items: &[Item],
    unscheduled: &[Unscheduled],
    now_ms: i64,
    day_end_ms: i64,
) -> Vec<Change> {
    let day_start = day_end_ms - DAY_MS;
    let minute = |ms: i64| ((ms - day_start).clamp(0, DAY_MS) / MINUTE_MS) as u16;
    let minute_up = |ms: i64| {
        let offset = (ms - day_start).clamp(0, DAY_MS);
        (offset.div_euclid(MINUTE_MS) + i64::from(offset % MINUTE_MS != 0)) as u16
    };
    let mut existing: Vec<TimelineBlock> = items
        .iter()
        .map(|item| {
            let start = minute(item.start_ms);
            TimelineBlock {
                id: item.id.clone(),
                label: String::new(),
                start_minute_24h: start,
                duration_minutes: minute_up(item.end()).saturating_sub(start),
            }
        })
        .collect();
    // Everything before now is taken.
    existing.push(TimelineBlock {
        id: String::from("before-now"),
        label: String::new(),
        start_minute_24h: 0,
        duration_minutes: minute_up(now_ms),
    });
    let mut ordered: Vec<&Unscheduled> = unscheduled.iter().collect();
    ordered.sort_by(|a, b| a.priority.cmp(&b.priority).then(a.name.cmp(&b.name)));
    let tasks: Vec<UnscheduledTask> = ordered
        .iter()
        .map(|task| UnscheduledTask {
            id: task.id.clone(),
            label: task.name.clone(),
            duration_minutes: (task.length_ms.unwrap_or(DEFAULT_LENGTH_MS) / MINUTE_MS)
                .clamp(0, 1440) as u16,
            billable: false,
        })
        .collect();
    auto_schedule(&existing, &tasks)
        .into_iter()
        .map(|placed| {
            let start = day_start + i64::from(placed.start_minute_24h) * MINUTE_MS;
            Change {
                id: placed.task_id,
                start_ms: Some(start),
                end_ms: Some(start + i64::from(placed.duration_minutes) * MINUTE_MS),
                done: false,
            }
        })
        .collect()
}

/// When to nudge for `item`: at End minus `lead_ms` ("5 minutes left") and at
/// End ("Time's up"). Re-arm both whenever the span changes.
pub fn nudge_times(item: &Item, lead_ms: i64) -> (i64, i64) {
    let end = item.end();
    ((end - lead_ms).max(item.start_ms), end)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY_START: i64 = 1_800_000_000_000 - (1_800_000_000_000 % DAY_MS);
    const DAY_END: i64 = DAY_START + DAY_MS;

    fn at(h: i64, m: i64) -> i64 {
        DAY_START + (h * 60 + m) * MINUTE_MS
    }

    fn ab() -> Vec<Item> {
        vec![
            Item::task("A", at(9, 0), at(9, 30)),
            Item::task("B", at(9, 30), at(10, 0)),
        ]
    }

    fn change<'a>(changes: &'a [Change], id: &str) -> &'a Change {
        changes
            .iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("no change for {id}: {changes:?}"))
    }

    fn span(changes: &[Change], id: &str) -> (Option<i64>, Option<i64>) {
        let c = change(changes, id);
        (c.start_ms, c.end_ms)
    }

    #[test]
    fn current_running_task_and_next_up() {
        let now = current(&ab(), at(9, 10)).expect("current");
        assert_eq!(now.current, "A");
        assert_eq!(now.left_ms, Some(20 * MINUTE_MS));
        assert_eq!(now.starts_in_ms, None);
        assert_eq!(now.next_up.as_deref(), Some("B"));
    }

    #[test]
    fn current_before_first_task_says_starts_in() {
        let now = current(&ab(), at(8, 48)).expect("current");
        assert_eq!(now.current, "A");
        assert_eq!(now.left_ms, None);
        assert_eq!(now.starts_in_ms, Some(12 * MINUTE_MS));
    }

    #[test]
    fn current_skips_fixed_and_done_items() {
        let mut items = ab();
        items[0].done = true;
        items.push(Item::fixed("T", at(9, 0), at(11, 0)));
        let now = current(&items, at(9, 10)).expect("current");
        assert_eq!(now.current, "B");
        assert_eq!(now.next_up, None);
    }

    #[test]
    fn current_none_when_day_is_over() {
        assert_eq!(current(&ab(), at(10, 30)), None);
    }

    #[test]
    fn missing_end_means_thirty_minutes() {
        let mut item = Item::task("A", at(9, 0), at(9, 0));
        item.end_ms = None;
        assert_eq!(item.length_ms(), DEFAULT_LENGTH_MS);
    }

    #[test]
    fn extend_pushes_next_task() {
        let changes = extend(&ab(), "A", 15 * MINUTE_MS, DAY_END);
        assert_eq!(span(&changes, "A"), (Some(at(9, 0)), Some(at(9, 45))));
        assert_eq!(span(&changes, "B"), (Some(at(9, 45)), Some(at(10, 15))));
    }

    #[test]
    fn extend_flows_past_fixed_item() {
        let mut items = ab();
        items.push(Item::fixed("T", at(10, 0), at(11, 0)));
        let changes = extend(&items, "A", 15 * MINUTE_MS, DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(11, 0)), Some(at(11, 30))));
        assert!(changes.iter().all(|c| c.id != "T"), "fixed item moved");
    }

    #[test]
    fn extend_leaves_tasks_with_room_alone() {
        let items = vec![
            Item::task("A", at(9, 0), at(9, 30)),
            Item::task("B", at(10, 0), at(10, 30)),
        ];
        let changes = extend(&items, "A", 15 * MINUTE_MS, DAY_END);
        assert_eq!(changes.len(), 1);
        assert_eq!(change(&changes, "A").end_ms, Some(at(9, 45)));
    }

    #[test]
    fn extend_ignores_fixed_items() {
        let items = vec![Item::fixed("T", at(9, 0), at(10, 0))];
        assert!(extend(&items, "T", 5 * MINUTE_MS, DAY_END).is_empty());
    }

    #[test]
    fn pause_then_resume_shifts_current_end_and_later_tasks() {
        let changes = resume(&ab(), "A", at(9, 10), at(9, 20), DAY_END);
        assert_eq!(span(&changes, "A"), (Some(at(9, 0)), Some(at(9, 40))));
        assert_eq!(span(&changes, "B"), (Some(at(9, 40)), Some(at(10, 10))));
    }

    #[test]
    fn resume_shifts_tasks_with_a_gap_too() {
        let items = vec![
            Item::task("A", at(9, 0), at(9, 30)),
            Item::task("B", at(11, 0), at(11, 30)),
        ];
        let changes = resume(&items, "A", at(9, 10), at(9, 20), DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(11, 10)), Some(at(11, 40))));
    }

    #[test]
    fn resume_without_pause_changes_nothing() {
        assert!(resume(&ab(), "A", at(9, 10), at(9, 10), DAY_END).is_empty());
    }

    #[test]
    fn done_early_sets_end_and_leaves_the_gap() {
        let changes = done(&ab(), "A", at(9, 20), DAY_END);
        let a = change(&changes, "A");
        assert!(a.done);
        assert_eq!((a.start_ms, a.end_ms), (Some(at(9, 0)), Some(at(9, 20))));
        assert!(changes.iter().all(|c| c.id != "B"), "B was pulled earlier");
    }

    #[test]
    fn start_next_now_after_done() {
        let mut items = ab();
        items[0].done = true;
        items[0].end_ms = Some(at(9, 20));
        let changes = start_next_now(&items, at(9, 20), DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(9, 20)), Some(at(9, 50))));
    }

    #[test]
    fn play_moves_later_task_to_now_and_pushes_the_rest() {
        let items = vec![
            Item::task("A", at(10, 0), at(10, 30)),
            Item::task("B", at(10, 30), at(11, 0)),
        ];
        let changes = play(&items, "B", at(9, 50), DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(9, 50)), Some(at(10, 20))));
        assert_eq!(span(&changes, "A"), (Some(at(10, 20)), Some(at(10, 50))));
    }

    #[test]
    fn play_lands_after_a_fixed_item_holding_now() {
        let items = vec![
            Item::fixed("T", at(9, 0), at(10, 0)),
            Item::task("A", at(11, 0), at(11, 30)),
        ];
        let changes = play(&items, "A", at(9, 30), DAY_END);
        assert_eq!(span(&changes, "A"), (Some(at(10, 0)), Some(at(10, 30))));
    }

    #[test]
    fn skip_moves_task_after_the_last_one() {
        let items = vec![
            Item::task("A", at(9, 0), at(9, 30)),
            Item::task("B", at(9, 30), at(10, 0)),
            Item::task("C", at(10, 0), at(10, 45)),
        ];
        let changes = skip(&items, "A", DAY_END);
        assert_eq!(span(&changes, "A"), (Some(at(10, 45)), Some(at(11, 15))));
        assert_eq!(changes.len(), 1, "B and C were moved: {changes:?}");
    }

    #[test]
    fn skip_past_midnight_unschedules_and_counts() {
        let items = vec![
            Item::task("A", at(23, 0), at(23, 30)),
            Item::task("B", at(23, 30), at(23, 50)),
        ];
        let changes = skip(&items, "A", DAY_END);
        assert_eq!(span(&changes, "A"), (None, None));
        assert_eq!(no_longer_fit(&changes), 1);
    }

    #[test]
    fn extend_past_midnight_unschedules_later_tasks() {
        let items = vec![
            Item::task("A", at(23, 0), at(23, 30)),
            Item::task("B", at(23, 30), at(23, 45)),
            Item::task("C", at(23, 45), at(23, 55)),
        ];
        let changes = extend(&items, "A", 25 * MINUTE_MS, DAY_END);
        assert_eq!(span(&changes, "B"), (None, None));
        assert_eq!(span(&changes, "C"), (None, None));
        assert_eq!(no_longer_fit(&changes), 2);
    }

    #[test]
    fn reorder_lays_out_from_the_running_task_start() {
        let order = vec!["B".to_string(), "A".to_string()];
        let changes = reorder(&ab(), &order, at(9, 10), DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(9, 0)), Some(at(9, 30))));
        assert_eq!(span(&changes, "A"), (Some(at(9, 30)), Some(at(10, 0))));
    }

    #[test]
    fn reorder_starts_at_now_when_nothing_runs_yet() {
        let items = vec![
            Item::task("A", at(8, 0), at(8, 30)),
            Item::task("B", at(10, 0), at(10, 30)),
        ];
        let order = vec!["B".to_string(), "A".to_string()];
        let changes = reorder(&items, &order, at(9, 0), DAY_END);
        assert_eq!(span(&changes, "B"), (Some(at(9, 0)), Some(at(9, 30))));
        assert_eq!(span(&changes, "A"), (Some(at(9, 30)), Some(at(10, 0))));
    }

    #[test]
    fn reorder_flows_around_fixed_items() {
        let mut items = ab();
        items.push(Item::fixed("T", at(9, 30), at(10, 0)));
        let order = vec!["B".to_string(), "A".to_string()];
        let changes = reorder(&items, &order, at(9, 10), DAY_END);
        assert_eq!(span(&changes, "A"), (Some(at(10, 0)), Some(at(10, 30))));
    }

    #[test]
    fn sort_by_priority_high_medium_low() {
        let mut items = vec![
            Item::task("L", at(9, 0), at(9, 30)),
            Item::task("M", at(9, 30), at(10, 0)),
            Item::task("H", at(10, 0), at(10, 30)),
        ];
        items[0].priority = Priority::Low;
        items[2].priority = Priority::High;
        let changes = sort_by_priority(&items, at(9, 10), DAY_END);
        assert_eq!(span(&changes, "H"), (Some(at(9, 0)), Some(at(9, 30))));
        assert_eq!(span(&changes, "M"), (Some(at(9, 30)), Some(at(10, 0))));
        assert_eq!(span(&changes, "L"), (Some(at(10, 0)), Some(at(10, 30))));
    }

    #[test]
    fn fit_unscheduled_by_priority_then_name_after_now() {
        let items = vec![Item::fixed("T", at(9, 30), at(10, 0))];
        let unscheduled = vec![
            Unscheduled {
                id: "b".into(),
                name: "Beta".into(),
                priority: Priority::Medium,
                length_ms: None,
            },
            Unscheduled {
                id: "a".into(),
                name: "Alpha".into(),
                priority: Priority::Medium,
                length_ms: Some(15 * MINUTE_MS),
            },
            Unscheduled {
                id: "h".into(),
                name: "Zed".into(),
                priority: Priority::High,
                length_ms: Some(20 * MINUTE_MS),
            },
        ];
        let changes = fit_unscheduled(&items, &unscheduled, at(9, 5), DAY_END);
        assert_eq!(span(&changes, "h"), (Some(at(9, 5)), Some(at(9, 25))));
        assert_eq!(span(&changes, "a"), (Some(at(10, 0)), Some(at(10, 15))));
        assert_eq!(span(&changes, "b"), (Some(at(10, 15)), Some(at(10, 45))));
    }

    #[test]
    fn fit_unscheduled_leaves_out_what_does_not_fit() {
        let unscheduled = vec![Unscheduled {
            id: "x".into(),
            name: "Late".into(),
            priority: Priority::Medium,
            length_ms: Some(60 * MINUTE_MS),
        }];
        assert!(fit_unscheduled(&[], &unscheduled, at(23, 30), DAY_END).is_empty());
    }

    #[test]
    fn nudge_times_at_lead_and_end() {
        let item = Item::task("A", at(9, 0), at(9, 30));
        assert_eq!(nudge_times(&item, 5 * MINUTE_MS), (at(9, 25), at(9, 30)));
        let moved = Item::task("A", at(9, 0), at(9, 45));
        assert_eq!(nudge_times(&moved, 5 * MINUTE_MS), (at(9, 40), at(9, 45)));
    }
}
