use api::{
    get_budget_period, get_spending_by_category, get_spending_over_time, get_transactions,
    list_groups,
    models::{BudgetPeriodConfig, Group, PeriodUnit, TransactionFilter},
    period::period_containing,
    set_budget_period,
};
use chrono::{Datelike, Local, NaiveDate};
use dioxus::prelude::*;
use rust_decimal::{prelude::ToPrimitive, Decimal};
use std::collections::HashSet;
use ui::{fmt_amount, tx_amount_color, TransactionList};
use uuid::Uuid;

use super::helpers::{build_groups, spend_net_expense};

// ---------------------------------------------------------------------------
// Helper: CSS class for a net value (positive = green, negative = red)
// ---------------------------------------------------------------------------

fn net_class(value: Decimal) -> &'static str {
    if value >= Decimal::ZERO {
        "time-table__net time-table__net--pos"
    } else {
        "time-table__net time-table__net--neg"
    }
}

#[derive(Clone, PartialEq)]
enum FilterMode {
    Month,
    Custom,
    Salary,
}

/// Default budget period when the household has none stored: a monthly cycle
/// starting on the 25th, shifted off Swedish red days.
fn default_period(today: NaiveDate) -> BudgetPeriodConfig {
    BudgetPeriodConfig {
        unit: PeriodUnit::Month,
        count: 1,
        anchor: month_anchor(today.year(), today.month(), 25),
        respect_red_days: true,
    }
}

/// A valid `NaiveDate` for `day` in the given year/month, clamped down to the
/// month's last day when `day` overflows it.
fn month_anchor(year: i32, month: u32, day: u32) -> NaiveDate {
    (1..=day)
        .rev()
        .find_map(|d| NaiveDate::from_ymd_opt(year, month, d))
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(year, month, 1).unwrap())
}

/// Encodes a config's unit+count as the `<select>` option value, e.g. `month:3`.
fn duration_value(cfg: &BudgetPeriodConfig) -> String {
    let unit = match cfg.unit {
        PeriodUnit::Day => "day",
        PeriodUnit::Month => "month",
    };
    format!("{unit}:{}", cfg.count)
}

// ---------------------------------------------------------------------------
// Component
// ---------------------------------------------------------------------------

#[component]
pub fn Analytics() -> Element {
    let today = Local::now().date_naive();
    let default_from = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap();

    // Filter mode — Month or Custom range
    let mut filter_mode = use_signal(|| FilterMode::Month);

    // Month mode state
    let mut sel_month = use_signal(|| today.month());
    let mut sel_year = use_signal(|| today.year());

    // Custom range state
    let mut custom_from = use_signal(|| default_from.to_string());
    let mut custom_to = use_signal(|| today.to_string());

    let mut selected_group: Signal<Option<Uuid>> = use_signal(|| None);
    let mut show_transactions = use_signal(|| false);
    let mut expanded_cats: Signal<HashSet<Uuid>> = use_signal(HashSet::new);

    // Salary / budget-period mode: load the stored config (or seed a default),
    // hold it as an editable draft, and track which period is in view.
    let saved_period = use_server_future(get_budget_period)?;
    let initial_cfg = saved_period()
        .and_then(|r| r.ok())
        .flatten()
        .unwrap_or_else(|| default_period(today));
    let mut period_cfg = use_signal(|| initial_cfg);
    let mut period_offset = use_signal(|| 0i32);
    let mut save_msg: Signal<Option<String>> = use_signal(|| None);

    let groups_res = use_resource(list_groups);
    let groups: Vec<Group> = groups_res().and_then(|r| r.ok()).unwrap_or_default();

    // Derive resolved NaiveDate range from whichever mode is active
    let date_from = use_memo(move || match filter_mode() {
        FilterMode::Month => NaiveDate::from_ymd_opt(sel_year(), sel_month(), 1).unwrap(),
        FilterMode::Custom => {
            NaiveDate::parse_from_str(&custom_from(), "%Y-%m-%d").unwrap_or(default_from)
        }
        FilterMode::Salary => period_containing(&period_cfg(), today, period_offset()).0,
    });
    let date_to = use_memo(move || match filter_mode() {
        FilterMode::Month => {
            let (y, m) = if sel_month() == 12 {
                (sel_year() + 1, 1)
            } else {
                (sel_year(), sel_month() + 1)
            };
            NaiveDate::from_ymd_opt(y, m, 1)
                .unwrap()
                .pred_opt()
                .unwrap()
        }
        FilterMode::Custom => NaiveDate::parse_from_str(&custom_to(), "%Y-%m-%d").unwrap_or(today),
        FilterMode::Salary => period_containing(&period_cfg(), today, period_offset()).1,
    });

    let category_spend_res = use_resource(move || {
        let from = date_from();
        let to = date_to();
        let gid = selected_group();
        async move { get_spending_by_category(from, to, gid).await }
    });

    let over_time_res = use_resource(move || {
        let from = date_from();
        let to = date_to();
        let gid = selected_group();
        async move { get_spending_over_time(from, to, gid).await }
    });

    let transactions_res = use_resource(move || {
        let from = date_from();
        let to = date_to();
        let gid = selected_group();
        async move {
            get_transactions(TransactionFilter {
                date_from: Some(from),
                date_to: Some(to),
                group_id: gid,
                exclude_ignored: true,
                ..Default::default()
            })
            .await
        }
    });

    // Totals summed across all returned rows (used by summary cards)
    let (total_expenses, total_income) = match over_time_res() {
        Some(Ok(ref rows)) => {
            let exp: Decimal = rows.iter().map(|r| r.expenses).sum();
            let inc: Decimal = rows.iter().map(|r| r.income).sum();
            (exp, inc)
        }
        _ => (Decimal::ZERO, Decimal::ZERO),
    };
    let net = total_income - total_expenses;

    // Human-readable label for the selected range
    let range_label: String = match filter_mode() {
        FilterMode::Month => format!("{} {}", date_from().format("%B"), sel_year()),
        FilterMode::Custom | FilterMode::Salary => format!("{} — {}", date_from(), date_to()),
    };

    rsx! {
        div {
            class: "view",
            h1 { class: "view__title", "Analytics" }

            // --- Filter mode toggle + fields ---
            div { class: "analytics-filter-block",

                // Mode toggle pills
                div { class: "analytics-mode-toggle",
                    button {
                        class: if matches!(filter_mode(), FilterMode::Month) {
                            "mode-pill mode-pill--active"
                        } else {
                            "mode-pill"
                        },
                        onclick: move |_| filter_mode.set(FilterMode::Month),
                        "Month"
                    }
                    button {
                        class: if matches!(filter_mode(), FilterMode::Custom) {
                            "mode-pill mode-pill--active"
                        } else {
                            "mode-pill"
                        },
                        onclick: move |_| filter_mode.set(FilterMode::Custom),
                        "Custom range"
                    }
                    button {
                        class: if matches!(filter_mode(), FilterMode::Salary) {
                            "mode-pill mode-pill--active"
                        } else {
                            "mode-pill"
                        },
                        onclick: move |_| filter_mode.set(FilterMode::Salary),
                        "Salary period"
                    }
                }

                div { class: "analytics-filters",

                    // Month mode fields
                    if matches!(filter_mode(), FilterMode::Month) {
                        div { class: "form-field",
                            label { class: "filter-label", "Month" }
                            select {
                                class: "input-std",
                                value: "{sel_month()}",
                                onchange: move |e: Event<FormData>| {
                                    if let Ok(v) = e.value().parse::<u32>() {
                                        sel_month.set(v);
                                    }
                                },
                                for m in 1u32..=12 {
                                    option {
                                        value: "{m}",
                                        selected: sel_month() == m,
                                        // Format any date with this month number to get the name
                                        {
                                            NaiveDate::from_ymd_opt(2000, m, 1)
                                                .map(|d| d.format("%B").to_string())
                                                .unwrap_or_default()
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "form-field",
                            label { class: "filter-label", "Year" }
                            select {
                                class: "input-std",
                                value: "{sel_year()}",
                                onchange: move |e: Event<FormData>| {
                                    if let Ok(v) = e.value().parse::<i32>() {
                                        sel_year.set(v);
                                    }
                                },
                                for y in (today.year() - 5)..=(today.year()) {
                                    option {
                                        value: "{y}",
                                        selected: sel_year() == y,
                                        "{y}"
                                    }
                                }
                            }
                        }
                    }

                    // Custom range fields
                    if matches!(filter_mode(), FilterMode::Custom) {
                        div { class: "form-field",
                            label { class: "filter-label", "From" }
                            input {
                                r#type: "date",
                                class: "input-std",
                                value: custom_from(),
                                oninput: move |e| custom_from.set(e.value()),
                            }
                        }
                        div { class: "form-field",
                            label { class: "filter-label", "To" }
                            input {
                                r#type: "date",
                                class: "input-std",
                                value: custom_to(),
                                oninput: move |e| custom_to.set(e.value()),
                            }
                        }
                    }

                    // Salary / budget-period fields
                    if matches!(filter_mode(), FilterMode::Salary) {
                        div { class: "form-field",
                            label { class: "filter-label", "Duration" }
                            select {
                                class: "input-std",
                                value: duration_value(&period_cfg()),
                                onchange: move |e: Event<FormData>| {
                                    if let Some((u, c)) = e.value().split_once(':') {
                                        if let Ok(count) = c.parse::<i32>() {
                                            period_cfg
                                                .with_mut(|cfg| {
                                                    cfg.unit = if u == "day" {
                                                        PeriodUnit::Day
                                                    } else {
                                                        PeriodUnit::Month
                                                    };
                                                    cfg.count = count;
                                                });
                                            period_offset.set(0);
                                        }
                                    }
                                },
                                option { value: "day:1", selected: duration_value(&period_cfg()) == "day:1", "1 day" }
                                option { value: "day:7", selected: duration_value(&period_cfg()) == "day:7", "7 days" }
                                option { value: "day:14", selected: duration_value(&period_cfg()) == "day:14", "14 days" }
                                option { value: "month:1", selected: duration_value(&period_cfg()) == "month:1", "1 month" }
                                option { value: "month:2", selected: duration_value(&period_cfg()) == "month:2", "2 months (bi-monthly)" }
                                option { value: "month:3", selected: duration_value(&period_cfg()) == "month:3", "3 months (quarterly)" }
                                option { value: "month:12", selected: duration_value(&period_cfg()) == "month:12", "12 months (yearly)" }
                            }
                        }

                        if matches!(period_cfg().unit, PeriodUnit::Month) {
                            div { class: "form-field",
                                label { class: "filter-label", "Start day" }
                                input {
                                    r#type: "number",
                                    class: "input-std",
                                    min: "1",
                                    max: "31",
                                    value: "{period_cfg().anchor.day()}",
                                    oninput: move |e| {
                                        if let Ok(day) = e.value().parse::<u32>() {
                                            period_cfg
                                                .with_mut(|cfg| {
                                                    cfg.anchor = month_anchor(
                                                        cfg.anchor.year(),
                                                        cfg.anchor.month(),
                                                        day.clamp(1, 31),
                                                    );
                                                });
                                            period_offset.set(0);
                                        }
                                    },
                                }
                            }
                            if period_cfg().count > 1 {
                                div { class: "form-field",
                                    label { class: "filter-label", "Start month" }
                                    select {
                                        class: "input-std",
                                        value: "{period_cfg().anchor.month()}",
                                        onchange: move |e: Event<FormData>| {
                                            if let Ok(m) = e.value().parse::<u32>() {
                                                period_cfg
                                                    .with_mut(|cfg| {
                                                        cfg.anchor = month_anchor(
                                                            cfg.anchor.year(),
                                                            m,
                                                            cfg.anchor.day(),
                                                        );
                                                    });
                                                period_offset.set(0);
                                            }
                                        },
                                        for m in 1u32..=12 {
                                            option {
                                                value: "{m}",
                                                selected: period_cfg().anchor.month() == m,
                                                {
                                                    NaiveDate::from_ymd_opt(2000, m, 1)
                                                        .map(|d| d.format("%B").to_string())
                                                        .unwrap_or_default()
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "form-field",
                                label { class: "filter-label", "\u{00a0}" }
                                label { class: "checkbox-row",
                                    input {
                                        r#type: "checkbox",
                                        checked: period_cfg().respect_red_days,
                                        oninput: move |e| {
                                            period_cfg.with_mut(|cfg| cfg.respect_red_days = e.checked());
                                            period_offset.set(0);
                                        },
                                    }
                                    span { "Respect red days" }
                                }
                            }
                        } else {
                            div { class: "form-field",
                                label { class: "filter-label", "Start date" }
                                input {
                                    r#type: "date",
                                    class: "input-std",
                                    value: "{period_cfg().anchor}",
                                    oninput: move |e| {
                                        if let Ok(d) = NaiveDate::parse_from_str(&e.value(), "%Y-%m-%d") {
                                            period_cfg.with_mut(|cfg| cfg.anchor = d);
                                            period_offset.set(0);
                                        }
                                    },
                                }
                            }
                        }

                        div { class: "form-field",
                            label { class: "filter-label", "\u{00a0}" }
                            button {
                                class: "btn-primary btn-primary--sm",
                                onclick: move |_| {
                                    let cfg = period_cfg();
                                    spawn(async move {
                                        match set_budget_period(cfg).await {
                                            Ok(_) => save_msg.set(Some("Saved".to_string())),
                                            Err(e) => save_msg.set(Some(format!("Error: {e}"))),
                                        }
                                    });
                                },
                                "Save period"
                            }
                        }
                    }

                    // Project filter — always visible
                    if !groups.is_empty() {
                        div { class: "form-field",
                            label { class: "filter-label", "Project" }
                            select {
                                class: "input-std",
                                onchange: move |e: Event<FormData>| {
                                    selected_group.set(Uuid::parse_str(&e.value()).ok());
                                },
                                option { value: "", "All projects" }
                                for g in groups.iter() {
                                    option { value: "{g.id}", "{g.name}" }
                                }
                            }
                        }
                    }
                }
            }

            // --- Salary period navigation ---
            if matches!(filter_mode(), FilterMode::Salary) {
                div { class: "salary-nav",
                    button {
                        class: "btn-ghost btn-ghost--sm",
                        onclick: move |_| period_offset.set(period_offset() - 1),
                        "‹ Prev"
                    }
                    span { class: "salary-nav__label", "{range_label}" }
                    button {
                        class: "btn-ghost btn-ghost--sm",
                        // The period at offset 0 contains today; any later period
                        // hasn't started yet, so don't allow navigating into the future.
                        disabled: period_offset() >= 0,
                        onclick: move |_| period_offset.set(period_offset() + 1),
                        "Next ›"
                    }
                    button {
                        class: "btn-text",
                        onclick: move |_| period_offset.set(0),
                        "This period"
                    }
                    if let Some(msg) = save_msg() {
                        span { class: "salary-nav__saved", "{msg}" }
                    }
                }
            }

            // --- Summary cards ---
            div { class: "analytics-summary",
                div { class: "summary-card summary-card--expense",
                    span { class: "summary-card__label", "Expenses" }
                    span { class: "summary-card__value", "{fmt_amount(total_expenses)}" }
                }
                div { class: "summary-card summary-card--income",
                    span { class: "summary-card__label", "Income" }
                    span { class: "summary-card__value", "{fmt_amount(total_income)}" }
                }
                div {
                    class: "summary-card summary-card--net",
                    style: "color: {tx_amount_color(net)};",
                    span { class: "summary-card__label", "Net" }
                    span { class: "summary-card__value", "{fmt_amount(net)}" }
                }
            }

            // --- Overview section ---
            // Single month: totals already shown in summary cards; just show a label.
            // Multi-month: show month-by-month breakdown table.
            match over_time_res() {
                None => rsx! { p { "Loading…" } },
                Some(Err(e)) => rsx! { p { class: "text-error", "Error: {e}" } },
                Some(Ok(rows)) if rows.is_empty() => rsx! {
                    p { style: "color: var(--text-muted); margin-bottom: 24px;",
                        "No data for selected range."
                    }
                },
                Some(Ok(rows)) if rows.len() == 1 || matches!(filter_mode(), FilterMode::Salary) => {
                    rsx! {
                        p { class: "analytics-range-label", "Showing: {range_label}" }
                    }
                }
                Some(Ok(rows)) => rsx! {
                    h2 { class: "view__section-title", "Monthly breakdown" }
                    div {
                        class: "time-table",
                        div {
                            class: "time-table__header",
                            span { "Period" }
                            span { class: "time-table__header-r", "Expenses" }
                            span { class: "time-table__header-r", "Income" }
                            span { class: "time-table__header-r", "Net" }
                        }
                        for row in rows.iter() {
                            {
                                let row_net = row.income - row.expenses;
                                rsx! {
                                    div {
                                        key: "{row.period_label}",
                                        class: "time-table__row",
                                        span { class: "time-table__period", "{row.period_label}" }
                                        span { class: "time-table__expense", "{fmt_amount(row.expenses)}" }
                                        span { class: "time-table__income",  "{fmt_amount(row.income)}" }
                                        span { class: "{net_class(row_net)}", "{fmt_amount(row_net)}" }
                                    }
                                }
                            }
                        }
                        div {
                            class: "time-table__row time-table__row--total",
                            span { class: "time-table__period", "Total" }
                            span { class: "time-table__expense", "{fmt_amount(total_expenses)}" }
                            span { class: "time-table__income", "{fmt_amount(total_income)}" }
                            span { class: "{net_class(net)}", "{fmt_amount(net)}" }
                        }
                    }
                },
            }

            // --- By category ---
            h2 { class: "view__section-title", "By category" }
            match category_spend_res() {
                None => rsx! { p { "Loading…" } },
                Some(Err(e)) => rsx! { p { class: "text-error", "Error: {e}" } },
                Some(Ok(cats)) if cats.is_empty() => rsx! {
                    p { style: "color: var(--text-muted);", "No categorised transactions in this range." }
                },
                Some(Ok(cats)) => {
                    let cat_groups = build_groups(&cats);
                    // Bar widths are a share of total *net* spending: each
                    // category's expenses minus any income booked to it. A
                    // category reimbursed to net-positive contributes nothing.
                    let total: f64 = cat_groups
                        .iter()
                        .filter_map(|g| g.net_expense().to_f64())
                        .sum();
                    rsx! {
                        div {
                            class: "cat-bars",
                            // Column headers: expense (debit) and income (credit).
                            div { class: "cat-bars__head",
                                span { class: "cat-bars__head-spacer" }
                                // Empty cell matching the per-row percentage column.
                                span { class: "cat-bar__pct" }
                                span { class: "cat-bar__debit", "Spent" }
                                span { class: "cat-bar__credit", "Received" }
                                span { class: "cat-bar__net", "Net" }
                            }
                            for group in cat_groups.iter() {
                                {
                                    let gid = group.id;
                                    let has_subs = !group.subcategories.is_empty();
                                    let pct = group.net_expense().to_f64()
                                        .map(|v| if total > 0.0 { v / total * 100.0 } else { 0.0 })
                                        .unwrap_or(0.0);
                                    let group_net = group.net();
                                    let label_class = if has_subs {
                                        "cat-bar__label-row cat-bar__label-row--clickable"
                                    } else {
                                        "cat-bar__label-row"
                                    };
                                    let arrow_class = if expanded_cats().contains(&gid) {
                                        "expand-arrow expand-arrow--open"
                                    } else {
                                        "expand-arrow"
                                    };
                                    rsx! {
                                        div {
                                            key: "{gid}",
                                            class: "cat-bar",
                                            div {
                                                class: "cat-bar__label-row-wrap",
                                                style: "display: flex; flex-direction: column; gap: 4px;",
                                                div {
                                                    class: "{label_class}",
                                                    onclick: move |_| {
                                                        if has_subs {
                                                            let mut exp = expanded_cats.write();
                                                            if exp.contains(&gid) {
                                                                exp.remove(&gid);
                                                            } else {
                                                                exp.insert(gid);
                                                            }
                                                        }
                                                    },
                                                    span {
                                                        class: "cat-bar__name-group",
                                                        span {
                                                            class: "color-dot color-dot--md",
                                                            style: "background: {group.color};",
                                                        }
                                                        "{group.name}"
                                                        if has_subs {
                                                            span { class: "{arrow_class}", "▶" }
                                                        }
                                                    }
                                                    span { class: "cat-bar__pct", "{pct:.1}%" }
                                                    // Debit (expense) column — always reserved so figures align.
                                                    span { class: "cat-bar__debit",
                                                        if group.expenses > Decimal::ZERO {
                                                            "{fmt_amount(group.expenses)}"
                                                        }
                                                    }
                                                    // Credit (income) column — always reserved so figures align.
                                                    span { class: "cat-bar__credit",
                                                        if group.income > Decimal::ZERO {
                                                            "{fmt_amount(group.income)}"
                                                        }
                                                    }
                                                    // Net column (income − expenses), coloured by sign.
                                                    span {
                                                        class: "cat-bar__net",
                                                        style: "color: {tx_amount_color(group_net)};",
                                                        "{fmt_amount(group_net)}"
                                                    }
                                                }
                                                div {
                                                    class: "cat-bar__track",
                                                    div { class: "cat-bar__tint", style: "background: {group.color};" }
                                                    div {
                                                        class: "cat-bar__fill",
                                                        style: "background: {group.color}; width: {pct:.1}%;",
                                                    }
                                                }
                                            }
                                            if expanded_cats().contains(&gid) && has_subs {
                                                div {
                                                    class: "cat-bar__subs",
                                                    for sub in group.subcategories.iter() {
                                                        {
                                                            let sub_pct = spend_net_expense(sub).to_f64()
                                                                .map(|v| if total > 0.0 { v / total * 100.0 } else { 0.0 })
                                                                .unwrap_or(0.0);
                                                            let sub_net = sub.income - sub.expenses;
                                                            rsx! {
                                                                div {
                                                                    key: "{sub.category_id}",
                                                                    class: "cat-bar__sub",
                                                                    div {
                                                                        class: "cat-bar__sub-label-row",
                                                                        span {
                                                                            class: "cat-bar__sub-name-group",
                                                                            span {
                                                                                class: "color-dot color-dot--sm",
                                                                                style: "background: {sub.category_color};",
                                                                            }
                                                                            "{sub.category_name}"
                                                                        }
                                                                        span { class: "cat-bar__sub-pct", "{sub_pct:.1}%" }
                                                                        span { class: "cat-bar__debit cat-bar__debit--sm",
                                                                            if sub.expenses > Decimal::ZERO {
                                                                                "{fmt_amount(sub.expenses)}"
                                                                            }
                                                                        }
                                                                        span { class: "cat-bar__credit cat-bar__credit--sm",
                                                                            if sub.income > Decimal::ZERO {
                                                                                "{fmt_amount(sub.income)}"
                                                                            }
                                                                        }
                                                                        span {
                                                                            class: "cat-bar__net cat-bar__net--sm",
                                                                            style: "color: {tx_amount_color(sub_net)};",
                                                                            "{fmt_amount(sub_net)}"
                                                                        }
                                                                    }
                                                                    div {
                                                                        class: "cat-bar__track cat-bar__track--sm",
                                                                        div { class: "cat-bar__tint", style: "background: {sub.category_color};" }
                                                                        div {
                                                                            class: "cat-bar__fill cat-bar__fill--sm",
                                                                            style: "background: {sub.category_color}; width: {sub_pct:.1}%;",
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }

            // --- Transaction drill-down toggle ---
            button {
                onclick: move |_| show_transactions.set(!show_transactions()),
                class: "btn-toggle",
                if show_transactions() { "Hide transactions" } else { "Show all transactions" }
            }

            if show_transactions() {
                match transactions_res() {
                    None => rsx! { p { "Loading…" } },
                    Some(Err(e)) => rsx! { p { class: "text-error", "Error: {e}" } },
                    Some(Ok(txs)) => rsx! {
                        TransactionList { transactions: txs, classify_action: None }
                    },
                }
            }
        }
    }
}
