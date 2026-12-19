use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const CHANNELS: [(&str, &str); 4] = [("web", "Web"), ("ios", "iOS"), ("android", "Android"), ("api", "API")];

const PLANS: [(&str, &str, &str); 3] =
    [("free", "Free", "No card on file"), ("pro", "Pro", "Monthly or yearly"), ("ultimate", "Ultimate", "Seat based")];

const PERMISSIONS: [(&str, &str); 5] =
    [("read", "Read"), ("write", "Write"), ("publish", "Publish"), ("admin", "Administer"), ("billing", "Billing")];

const REGIONS: [(&str, &str); 4] = [("emea", "EMEA"), ("amer", "AMER"), ("apac", "APAC"), ("latam", "LATAM")];

/// Une ligne à la hauteur de celles du menu fourni.
const ROW: &str =
    "hover:bg-accent flex cursor-pointer items-center gap-2 rounded-md px-2 py-1 leading-normal font-normal";

/// Chaque appui écrit dans la requête sans fermer : plusieurs choix, un seul geste.
#[component]
fn ChannelToggles(props: FilterEditorProps) -> impl IntoView {
    let value = props.value;
    let label = props.field.label.clone();
    let on_change = move |next: Vec<String>| {
        props.set(next.clone());
        props.commit_open(next);
    };
    view! {
        <div class="p-2">
            <ToggleGroup
                multiple=true
                variant=ToggleVariant::Outline
                spacing=0.0
                attr:aria-label=label
                value=Signal::derive(move || value.with(FilterValue::to_strings))
                on_value_change=on_change
            >
                {CHANNELS
                    .map(|(value, label)| view! { <ToggleGroupItem value=value>{label}</ToggleGroupItem> })
                    .collect_view()}
            </ToggleGroup>
        </div>
    }
}

/// Un seul choix possible : choisir valide et ferme.
#[component]
fn PlanRadios(props: FilterEditorProps) -> impl IntoView {
    let value = props.value;
    let label = props.field.label.clone();
    view! {
        <RadioGroup
            class="flex w-56 flex-col p-1"
            attr:aria-label=label
            value=Signal::derive(move || value.with(|value| value.as_str().unwrap_or_default().to_string()))
            on_value_change=move |next: String| props.commit_value(next)
        >
            {PLANS
                .map(|(value, label, hint)| {
                    view! {
                        <Label class=cn!(ROW, "items-start")>
                            <RadioGroupItem value=value class="mt-0.5" />
                            <span class="flex flex-col gap-0.5">
                                <span class="text-sm">{label}</span>
                                <span class="text-muted-foreground text-xs">{hint}</span>
                            </span>
                        </Label>
                    }
                })
                .collect_view()}
        </RadioGroup>
    }
}

/// Chaque case compte tout de suite ; le pied n'offre donc que ce qu'elles ne font pas : tout vider.
#[component]
fn PermissionChecks(props: FilterEditorProps) -> impl IntoView {
    let (value, labels) = (props.value, props.labels);
    let current = Signal::derive(move || value.with(FilterValue::to_strings));
    let write = Callback::new(move |next: Vec<String>| {
        props.set(next.clone());
        props.commit_open(next);
    });
    let toggle = move |entry: &str, checked: bool| {
        let mut next = current.get_untracked();
        next.retain(|other| other != entry);
        if checked {
            next.push(entry.to_string());
        }
        write.run(next);
    };
    let rows = PERMISSIONS
        .map(|(value, label)| {
            view! {
                <Label class=ROW>
                    <Checkbox
                        checked=Signal::derive(move || current.with(|current| current.iter().any(|entry| entry == value)))
                        on_checked_change=move |checked| toggle(value, checked)
                    />
                    <span class="text-sm">{label}</span>
                </Label>
            }
        })
        .collect_view();
    view! {
        <div class="flex w-56 flex-col p-1">
            {rows}
            <div class="mt-1 flex items-center justify-between gap-2 border-t ps-2 pt-1">
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || (labels.value_count)(current.with(Vec::len))}
                </span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=Signal::derive(move || current.with(Vec::is_empty))
                    on:click=move |_| write.run(Vec::new())
                >
                    {labels.clear}
                </Button>
            </div>
        </div>
    }
}

/// La valeur est l'état même de l'interrupteur : le basculer suffit.
#[component]
fn EnabledSwitch(props: FilterEditorProps) -> impl IntoView {
    let value = props.value;
    let label = props.field.label.clone();
    view! {
        <Label class="flex w-40 cursor-pointer items-center justify-between gap-3 p-2 font-normal">
            <span class="text-sm">{label.clone()}</span>
            <Switch
                checked=Signal::derive(move || value.with(|value| value.as_bool() == Some(true)))
                on_checked_change=move |checked: bool| props.commit_value(checked)
                attr:aria-label=label
            />
        </Label>
    }
}

/// Le menu du système, qui devient une roue sur téléphone. Sa ligne vide retire la valeur.
#[component]
fn RegionSelect(props: FilterEditorProps) -> impl IntoView {
    let value = props.value;
    let label = props.field.label.clone();
    let options = REGIONS
        .map(|(value, label)| {
            view! { <NativeSelectOption value=value>{label}</NativeSelectOption> }
        })
        .collect_view();
    view! {
        <div class="w-48 p-2">
            <NativeSelect
                class="w-full"
                attr:aria-label=label
                value=Signal::derive(move || value.with(|value| value.as_str().unwrap_or_default().to_string()))
                on:change=move |ev| {
                    let next = event_target_value(&ev);
                    if next.is_empty() { props.commit() } else { props.commit_value(next) }
                }
            >
                <NativeSelectOption value="">"Any region"</NativeSelectOption>
                {options}
            </NativeSelect>
        </div>
    }
}

/// Le premier choix par son nom, puis le nombre des autres.
fn picked_labels(options: &[FilterOption], empty: &'static str) -> AnyView {
    let [first, others @ ..] = options else { return empty.into_any() };
    let more = (!others.is_empty()).then(|| {
        view! { <span class="text-muted-foreground text-xs tabular-nums">"+" {others.len()}</span> }
    });
    view! {
        <span class="flex items-center gap-1.5">
            {first.label.clone()}
            {more}
        </span>
    }
    .into_any()
}

fn schema() -> Vec<FilterField> {
    let option = |(value, label): (&str, &str)| FilterOption::new(value, label);
    vec![
        FilterField::new("channel", "Channel")
            .value_type(FilterValueType::Multiselect)
            .options(CHANNELS.map(option))
            .editor(|props| view! { <ChannelToggles props=props /> }.into_any())
            .render_value(|display| picked_labels(&display.options, "any channel"))
            .icon(|| view! { <Icon icon=lucide::MONITOR_SMARTPHONE_ICON /> }),
        FilterField::new("plan", "Plan")
            .value_type(FilterValueType::Select)
            .options(PLANS.map(|(value, label, _)| FilterOption::new(value, label)))
            .editor(|props| view! { <PlanRadios props=props /> }.into_any())
            .icon(|| view! { <Icon icon=lucide::CREDIT_CARD_ICON /> }),
        FilterField::new("permissions", "Permissions")
            .value_type(FilterValueType::Multiselect)
            .options(PERMISSIONS.map(option))
            .editor(|props| view! { <PermissionChecks props=props /> }.into_any())
            .render_value(|display| picked_labels(&display.options, "any permission"))
            .icon(|| view! { <Icon icon=lucide::SHIELD_CHECK_ICON /> }),
        FilterField::new("region", "Region")
            .value_type(FilterValueType::Select)
            .options(REGIONS.map(option))
            .editor(|props| view! { <RegionSelect props=props /> }.into_any())
            .icon(|| view! { <Icon icon=lucide::GLOBE_ICON /> }),
        FilterField::new("twoFactor", "2FA")
            .value_type(FilterValueType::Boolean)
            .editor(|props| view! { <EnabledSwitch props=props /> }.into_any())
            .render_value(|display| if display.value.as_bool() == Some(true) { "on" } else { "off" }.into_any())
            .icon(|| view! { <Icon icon=lucide::KEY_ROUND_ICON /> }),
    ]
}

#[component]
pub fn CFilters8() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["channel"], "has_any_of").value(vec!["web", "ios"]),
        FilterRule::new("seed-2", ["plan"], "is").value("pro"),
        FilterRule::new("seed-3", ["region"], "is").value("emea"),
        FilterRule::new("seed-4", ["twoFactor"], "is").value(true),
    ]));
    view! {
        <Filters
            fields=schema()
            query=query
            on_query_change=move |change: FilterChange| query.set(change.query)
            show_clear=true
        />
    }
}
