use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// La cellule fixe la largeur du panneau, et les semaines se resserrent pour tenir sous la barre.
const DAY_GRID: &str = "p-0 [--cell-size:--spacing(7)] [&_.rdp-month]:gap-2 [&_tbody_tr]:mt-1";

const DAY_FORMAT: &str = "MMM d, yyyy";

/// Une date, ou les deux bornes d'une période.
fn dates(value: &FilterValue) -> Vec<FilterDateValue> {
    let parts = value.as_list().map_or_else(|| vec![value.clone()], <[FilterValue]>::to_vec);
    parts.iter().filter_map(FilterDateValue::from_value).collect()
}

fn period(from: impl Into<FilterDateValue>, to: impl Into<FilterDateValue>) -> FilterValue {
    FilterValue::List(vec![from.into().into(), to.into().into()])
}

/// Les `count` derniers jours, aujourd'hui compris. La période reste relative : elle suivra le calendrier.
fn last_days(count: i32) -> FilterValue {
    period(FilterRelativeDate::new(FilterDateUnit::Day, 1 - count), FilterRelativeDate::TODAY)
}

/// Un jour : une phrase à taper, ou une date à cliquer.
#[component]
fn SingleDate(props: FilterEditorProps) -> impl IntoView {
    let props = StoredValue::new(props);
    let value = props.with_value(|props| props.value);
    let current = Signal::derive(move || value.with(dates).into_iter().next());
    let text = RwSignal::new(current.get_untracked().map(|date| date.format(DAY_FORMAT)).unwrap_or_default());
    let selected = Signal::derive(move || current.get()?.resolve(Date::today()));
    let pick = move |date: Option<Date>| {
        if let Some(date) = date {
            props.with_value(|props| props.commit_value(FilterDateValue::from(date)));
        }
    };
    let on_input = move |phrase: String| {
        // Une phrase inachevée n'efface pas la date déjà choisie.
        if let Some(date) = FilterDateValue::parse(&phrase, Date::today()) {
            props.with_value(|props| props.set(date));
        }
        text.set(phrase);
    };
    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            let typed = FilterDateValue::parse(&text.get_untracked(), Date::today());
            match typed.or_else(|| current.get_untracked()) {
                Some(date) => props.with_value(|props| props.commit_value(date)),
                None => props.with_value(|props| props.commit()),
            }
        }
        "Escape" => {
            ev.prevent_default();
            ev.stop_propagation();
            props.with_value(|props| props.cancel());
        }
        _ => {}
    };
    view! {
        <div class="flex flex-col gap-2 p-2">
            <Input
                attr:value=text.get_untracked()
                prop:value=text
                attr:placeholder="today, next friday..."
                attr:aria-label=props.with_value(|props| props.field.label.clone())
                on:input=move |ev| on_input(event_target_value(&ev))
                on:keydown=on_key
            />
            <Calendar
                class=DAY_GRID
                selected=CalendarSelection::single(selected, pick)
                default_month=selected.get_untracked()
            />
        </div>
    }
}

/// Une période : deux raccourcis, deux mois, et une validation, car il faut deux clics pour la dire.
#[component]
fn DateRangePanel(props: FilterEditorProps) -> impl IntoView {
    let labels = props.labels;
    let props = StoredValue::new(props);
    let value = props.with_value(|props| props.value);
    let selected = Signal::derive(move || {
        let today = Date::today();
        let mut days = value.with(dates).into_iter().map(|date| date.resolve(today));
        Some(DateRange { from: days.next()??, to: days.next().flatten() })
    });
    let select = move |range: Option<DateRange>| {
        if let Some(DateRange { from, to }) = range {
            props.with_value(|props| props.set(period(from, to.unwrap_or(from))));
        }
    };
    let presets = [("Last 7 days", 7), ("Last 30 days", 30)].map(|(label, count)| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on:click=move |_| props.with_value(|props| props.commit_value(last_days(count)))
            >
                {label}
            </Button>
        }
    });
    view! {
        <div class="flex flex-col gap-2 p-2">
            <div class="grid grid-cols-2 gap-1.5">{presets}</div>
            <Calendar
                number_of_months=2
                class=DAY_GRID
                selected=CalendarSelection::range(selected, select)
                default_month=selected.get_untracked().map(|range| range.from)
            />
            <div class="-mx-2 flex items-center justify-end gap-1.5 border-t px-2 pt-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on:click=move |_| props.with_value(|props| props.cancel())
                >
                    {labels.discard}
                </Button>
                <Button
                    size=ButtonSize::Sm
                    disabled=Signal::derive(move || selected.get().is_none())
                    on:click=move |_| props.with_value(|props| props.commit())
                >
                    {labels.apply}
                </Button>
            </div>
        </div>
    }
}

/// L'opérateur décide : un calendrier pour un jour, deux pour une période.
fn date_editor(props: FilterEditorProps) -> AnyView {
    if props.operator.arity == FilterArity::Range {
        view! { <DateRangePanel props=props /> }.into_any()
    } else {
        view! { <SingleDate props=props /> }.into_any()
    }
}

fn date_operators() -> Vec<FilterOperator> {
    use FilterArity::{None, One, Range};
    [
        ("is", "is", One, "is_not"),
        ("is_not", "is not", One, "is"),
        ("is_before", "is before", One, "is_on_or_after"),
        ("is_after", "is after", One, "is_on_or_before"),
        ("is_on_or_before", "is on or before", One, "is_after"),
        ("is_on_or_after", "is on or after", One, "is_before"),
        ("between", "is between", Range, "not_between"),
        ("not_between", "is not between", Range, "between"),
        ("empty", "is empty", None, "not_empty"),
        ("not_empty", "is not empty", None, "empty"),
    ]
    .into_iter()
    .map(|(value, label, arity, inverse)| FilterOperator::new(value, label).arity(arity).inverse(inverse))
    .collect()
}

/// La valeur en une phrase : « today » reste « today », et ne se fige pas au jour du filtre.
fn date_text(display: &FilterValueDisplay) -> String {
    match &dates(&display.value)[..] {
        [from, to] => (display.labels.value_range)(&from.format(DAY_FORMAT), &to.format(DAY_FORMAT)),
        [date] => date.format(DAY_FORMAT),
        _ => "Select time".to_string(),
    }
}

fn date_field(id: &str, label: &str, default_operator: &str) -> FilterField {
    FilterField::new(id, label)
        .operators(date_operators())
        .default_operator(default_operator)
        .editor(date_editor)
        .render_value(|display| date_text(display).into_any())
        .value_text(date_text)
}

#[component]
pub fn CFilters5() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([FilterRule::new("seed-1", ["window"], "between").value(last_days(7))]));
    let fields = vec![
        date_field("createdAt", "Created", "is").icon(|| view! { <Icon icon=lucide::CALENDAR_ICON /> }),
        date_field("window", "Active window", "between").icon(|| view! { <Icon icon=lucide::CALENDAR_RANGE_ICON /> }),
    ];
    view! {
        <Filters
            fields=fields
            query=query
            on_query_change=move |change: FilterChange| query.set(change.query)
            show_clear=true
        />
    }
}
