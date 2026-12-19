use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Bornes et écriture d'un champ, partagées par le curseur, la puce et son nom accessible.
#[derive(Clone, Copy)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    format: fn(f64) -> String,
}

const SCORE: Scale = Scale { min: 0.0, max: 100.0, step: 1.0, format: |value| value.to_string() };

const PRICE: Scale = Scale {
    min: 0.0,
    max: 5000.0,
    step: 50.0,
    format: |value| format!("${}", NumberFormat::default().format(value, "en-US")),
};

/// Deux poignées pour « entre », une seule sinon. Seul « Appliquer » écrit dans la requête.
#[component]
fn SliderEditor(scale: Scale, props: FilterEditorProps) -> impl IntoView {
    let Scale { min, max, step, format } = scale;
    let (value, labels, label) = (props.value, props.labels, props.field.label.clone());
    let dual = props.operator.arity == FilterArity::Range;
    let props = StoredValue::new(props);
    let current = Signal::derive(move || {
        value.with(|value| match value {
            FilterValue::List(bounds) if dual => bounds.iter().filter_map(FilterValue::as_number).collect(),
            _ if dual => vec![min, max],
            value => vec![value.as_number().unwrap_or(min)],
        })
    });
    let stored = move |thumbs: &[f64]| if dual { thumbs.to_vec().into() } else { FilterValue::from(thumbs[0]) };
    let reading = move || match current.get()[..] {
        [from, to] => (labels.value_range)(&format(from), &format(to)),
        [only, ..] => format(only),
        [] => String::new(),
    };
    let on_slide = move |thumbs: Vec<f64>| props.with_value(|props| props.set(stored(&thumbs)));
    let commit = move || props.with_value(|props| props.commit_value(stored(&current.get_untracked())));
    let cancel = move || props.with_value(|props| props.cancel());
    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            commit();
        }
        "Escape" => {
            ev.prevent_default();
            ev.stop_propagation();
            cancel();
        }
        _ => {}
    };
    view! {
        <div class="flex w-64 flex-col gap-2 p-2">
            <div class="flex items-baseline justify-between gap-2">
                <span class="text-muted-foreground min-w-0 truncate text-xs font-medium">{label}</span>
                <span class="shrink-0 text-sm font-medium tabular-nums">{reading}</span>
            </div>
            <div class="flex items-center gap-2">
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{format(min)}</span>
                <Slider
                    class="min-w-0 flex-1"
                    value=current
                    min=min
                    max=max
                    step=step
                    on_value_change=on_slide
                    on:keydown=on_key
                />
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{format(max)}</span>
            </div>
            <div class="flex items-center justify-end gap-1.5 pt-1">
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=move |_| cancel()>
                    {labels.discard}
                </Button>
                <Button size=ButtonSize::Sm on:click=move |_| commit()>
                    {labels.apply}
                </Button>
            </div>
        </div>
    }
}

/// Le curseur en miniature, sur la puce fermée.
#[component]
fn MiniTrack(scale: Scale, from: f64, to: f64) -> impl IntoView {
    let at = |value: f64| ((value - scale.min) / (scale.max - scale.min)).clamp(0.0, 1.0);
    let start = at(from);
    let end = at(to).max(start);
    view! {
        <span aria-hidden="true" class="bg-muted relative inline-block h-1 w-8 shrink-0 rounded-full">
            <span
                class="bg-primary absolute inset-y-0 rounded-full"
                style=format!("left:{}%;right:{}%", start * 100.0, (1.0 - end) * 100.0)
            />
        </span>
    }
}

/// La partie de l'échelle que la règle retient, et sa lecture.
fn read_band(scale: Scale, display: &FilterValueDisplay) -> Option<(f64, f64, String)> {
    let Scale { min, max, format, .. } = scale;
    if let Some([from, to]) = display.value.as_list() {
        let (from, to) = (from.as_number()?, to.as_number()?);
        return Some((from, to, (display.labels.value_range)(&format(from), &format(to))));
    }
    let value = display.value.as_number()?;
    // « Au moins » remplit la piste après la valeur, « au plus » avant elle.
    let upward = matches!(display.operator.value.as_str(), "gte" | "gt");
    let (from, to) = if upward { (value, max) } else { (min, value) };
    Some((from, to, format(value)))
}

fn slider_value(scale: Scale, empty: &'static str, display: &FilterValueDisplay) -> AnyView {
    let Some((from, to, text)) = read_band(scale, display) else { return empty.into_any() };
    let ceiling = (scale.format)(scale.max);
    // Le plafond disparaît quand la valeur le nomme déjà.
    let ceiling = (!text.contains(&ceiling)).then(|| {
        view! { <span class="text-muted-foreground text-xs tabular-nums">"/ " {ceiling}</span> }
    });
    view! {
        <span class="flex items-center gap-1.5">
            <MiniTrack scale=scale from=from to=to />
            <span class="flex items-baseline gap-1">
                <span class="tabular-nums">{text}</span>
                {ceiling}
            </span>
        </span>
    }
    .into_any()
}

fn slider_field(field: FilterField, scale: Scale, empty: &'static str) -> FilterField {
    field
        .editor(move |props| view! { <SliderEditor scale=scale props=props /> }.into_any())
        .render_value(move |display| slider_value(scale, empty, display))
        .value_text(move |display| read_band(scale, display).map_or_else(|| empty.to_string(), |(_, _, text)| text))
}

fn schema() -> Vec<FilterField> {
    let score = FilterField::new("score", "Health score")
        .value_type(FilterValueType::Range)
        .default_operator("between")
        .icon(|| view! { <Icon icon=lucide::ACTIVITY_ICON /> });
    let spend = FilterField::new("mrr", "Monthly spend")
        .value_type(FilterValueType::Number)
        .default_operator("gte")
        .icon(|| view! { <Icon icon=lucide::BANKNOTE_ICON /> });
    vec![
        slider_field(score, SCORE, "any score"),
        slider_field(spend, PRICE, "any amount"),
        FilterField::new("account", "Account").icon(|| view! { <Icon icon=lucide::BUILDING2_ICON /> }),
    ]
}

#[component]
pub fn CFilters6() -> impl IntoView {
    let query =
        RwSignal::new(FilterQuery::new([FilterRule::new("seed-1", ["score"], "between").value(vec![30.0, 70.0])]));
    view! {
        <Filters
            fields=schema()
            query=query
            on_query_change=move |change: FilterChange| query.set(change.query)
            show_clear=true
        />
    }
}
