use std::cell::RefCell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use db_core::{PropertyValue, SchemaRegistry};
use slint::ComponentHandle;
use tool_community_engine::{
    advance_stage, create_voting_topic, inject_voting_topic_schema, mount_roadmap, net_votes,
    record_topic_vote, sample_topics, top_active_polls,
};
use tool_time_engine::{
    auto_schedule, create_radial_time_block, inject_time_block_schema, sample_timeline_blocks,
    sample_unscheduled_tasks, BillableTimer,
};

use crate::tol_cal::{
    estimate_compound_and_1099, format_dollars, ESTIMATE_NET_1099_CENTS, ESTIMATE_PRINCIPAL_CENTS,
    ESTIMATE_RATE_BPS, ESTIMATE_YEARS,
};
use crate::{CentralWin11Shell, TolCalState, TolTimState, TolVotState};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn clock_label(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

fn publish_timer(window: &CentralWin11Shell, timer: &BillableTimer) {
    let state = window.global::<TolTimState>();
    state.set_timer_running(timer.is_running());
    state.set_timer_label(timer.pill_label(now_ms()).into());
}

/// Binds Sprint 13 time, voting, and tax controls to the Rust tools.
pub fn wire_tol_tools(window: &CentralWin11Shell) {
    wire_tim(window);
    wire_vot(window);
    wire_cal(window);
}

fn wire_tim(window: &CentralWin11Shell) {
    let timer = Rc::new(RefCell::new(BillableTimer::new()));
    publish_timer(window, &timer.borrow());

    let blocks = sample_timeline_blocks();
    let tasks = sample_unscheduled_tasks();
    let state = window.global::<TolTimState>();
    let occupied = blocks
        .iter()
        .map(|block| {
            let end = block
                .start_minute_24h
                .saturating_add(block.duration_minutes)
                .min(1440);
            format!(
                "{} {}–{}",
                block.label,
                clock_label(block.start_minute_24h),
                clock_label(end)
            )
        })
        .collect::<Vec<_>>()
        .join(" · ");
    state.set_occupied_label(occupied.into());
    if let Some(task) = tasks.first() {
        state.set_schedule_label(
            format!("{} · {}m unscheduled", task.label, task.duration_minutes).into(),
        );
    }
    state.set_schedule_status("idle".into());

    let weak = window.as_weak();
    state.on_inject_schema(move || {
        let mut registry = SchemaRegistry::default();
        let schema = inject_time_block_schema(&mut registry);
        let doc = create_radial_time_block(
            "time-block-sample",
            "space-personal-vault",
            "Deep work",
            540,
            60,
            true,
        );
        let status = match registry.validate(&doc) {
            Ok(()) => format!("injected:{}", schema.object_type.canonical_name()),
            Err(error) => format!("invalid:{error}"),
        };
        if let Some(window) = weak.upgrade() {
            window
                .global::<TolTimState>()
                .set_schema_status(status.into());
        }
    });

    let weak = window.as_weak();
    let timer_toggle = timer.clone();
    state.on_toggle_timer(move || {
        let mut timer = timer_toggle.borrow_mut();
        let now = now_ms();
        if timer.is_running() {
            timer.stop(now);
        } else {
            timer.start(now);
        }
        if let Some(window) = weak.upgrade() {
            publish_timer(&window, &timer);
        }
    });

    let weak = window.as_weak();
    let timer_tick = timer.clone();
    state.on_tick_timer(move || {
        if let Some(window) = weak.upgrade() {
            publish_timer(&window, &timer_tick.borrow());
        }
    });

    let weak = window.as_weak();
    state.on_schedule_gap(move || {
        let placed = auto_schedule(&sample_timeline_blocks(), &sample_unscheduled_tasks());
        let Some(first) = placed.first() else {
            return;
        };
        let Some(window) = weak.upgrade() else {
            return;
        };
        let state = window.global::<TolTimState>();
        state.set_schedule_status(format!("mounted:{}", first.start_minute_24h).into());
        state.set_schedule_label(
            format!(
                "{} · {} · {}m",
                first.label,
                clock_label(first.start_minute_24h),
                first.duration_minutes
            )
            .into(),
        );
    });
}

fn wire_vot(window: &CentralWin11Shell) {
    let topics = sample_topics();
    let board = mount_roadmap(&topics);
    let state = window.global::<TolVotState>();
    if let Some((_, titles)) = board.iter().find(|(stage, _)| *stage == "RFC") {
        if let Some(title) = titles.first() {
            state.set_board_topic((*title).into());
            state.set_board_stage("RFC".into());
        }
    }
    if let Some(top) = top_active_polls(&topics, 1).first() {
        let net = net_votes(top);
        state.set_poll_title(top.title.clone().into());
        state.set_poll_upvotes(i32::try_from(top.upvotes).unwrap_or(0));
        state.set_poll_downvotes(i32::try_from(top.downvotes).unwrap_or(0));
        state.set_poll_net(i32::try_from(net).unwrap_or(0));
        state.set_poll_net_label(format!("Net {net}").into());
        state.set_poll_status(format!("{}:{net}", top.title).into());
    }

    let weak = window.as_weak();
    state.on_inject_schema(move || {
        let mut registry = SchemaRegistry::default();
        let schema = inject_voting_topic_schema(&mut registry);
        let doc = create_voting_topic(
            "voting-topic-sample",
            "space-personal-vault",
            "Ship time tools",
            3,
            0,
            "RFC",
        );
        let status = match registry.validate(&doc) {
            Ok(()) => format!("injected:{}", schema.object_type.canonical_name()),
            Err(error) => format!("invalid:{error}"),
        };
        if let Some(window) = weak.upgrade() {
            window
                .global::<TolVotState>()
                .set_schema_status(status.into());
        }
    });

    let weak = window.as_weak();
    state.on_advance_topic(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let state = window.global::<TolVotState>();
        let next = advance_stage(&state.get_board_stage());
        state.set_board_stage(next.into());
    });

    let weak = window.as_weak();
    state.on_upvote_top_poll(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let state = window.global::<TolVotState>();
        let title = state.get_poll_title().to_string();
        let mut doc = create_voting_topic(
            "topic-native-shell",
            "space-personal-vault",
            &title,
            i64::from(state.get_poll_upvotes()),
            i64::from(state.get_poll_downvotes()),
            "ActiveVote",
        );
        let net = record_topic_vote(&mut doc, true);
        let upvotes = doc
            .public_properties
            .get("upvotes")
            .and_then(PropertyValue::as_number)
            .unwrap_or(0.0) as i32;
        state.set_poll_upvotes(upvotes);
        state.set_poll_net(i32::try_from(net).unwrap_or(0));
        state.set_poll_net_label(format!("Net {net}").into());
        state.set_poll_status(format!("{title}:{net}").into());
    });
}

fn wire_cal(window: &CentralWin11Shell) {
    let state = window.global::<TolCalState>();
    state.set_principal_cents(i32::try_from(ESTIMATE_PRINCIPAL_CENTS).unwrap_or(0));
    state.set_annual_rate_bps(ESTIMATE_RATE_BPS);
    state.set_years(i32::try_from(ESTIMATE_YEARS).unwrap_or(0));
    state.set_net_1099_cents(i32::try_from(ESTIMATE_NET_1099_CENTS).unwrap_or(0));
    state.set_assumptions(
        format!(
            "${} at {}% for {} years",
            ESTIMATE_PRINCIPAL_CENTS / 100,
            ESTIMATE_RATE_BPS / 100,
            ESTIMATE_YEARS
        )
        .into(),
    );
    state.set_net_label(format!("1099 net ${}", ESTIMATE_NET_1099_CENTS / 100).into());
    state.set_future_label("—".into());
    state.set_tax_label("—".into());
    state.set_estimate_status("idle".into());

    let weak = window.as_weak();
    state.on_estimate(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let state = window.global::<TolCalState>();
        let estimate = estimate_compound_and_1099(
            i64::from(state.get_principal_cents()),
            state.get_annual_rate_bps(),
            u32::try_from(state.get_years()).unwrap_or(0),
            i64::from(state.get_net_1099_cents()),
        );
        state.set_future_label(format_dollars(estimate.future_value_cents).into());
        state.set_tax_label(format_dollars(estimate.se_tax_cents).into());
        state.set_estimate_status(
            format!(
                "fv:{};se:{}",
                estimate.future_value_cents, estimate.se_tax_cents
            )
            .into(),
        );
    });
}
