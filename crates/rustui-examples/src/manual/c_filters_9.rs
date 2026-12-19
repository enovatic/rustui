use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Largeur de l'éditeur de texte fourni : la surface ne change pas de taille d'une puce à l'autre.
const PANEL: &str = "flex w-64 flex-col gap-2 p-2";
const HELPER: &str = "text-muted-foreground text-xs";

fn dollars(value: f64) -> String {
    format!("${}", NumberFormat::default().format(value, "en-US"))
}

fn to_number(raw: &str) -> Option<f64> {
    raw.replace(',', "").trim().parse().ok()
}

/// Annuler et appliquer, comme dans les éditeurs fournis.
#[component]
fn Footer(
    labels: FilterLabels,
    #[prop(into)] on_cancel: Callback<()>,
    #[prop(into)] on_apply: Callback<()>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="flex items-center justify-end gap-1.5 pt-1">
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=move |_| on_cancel.run(())>
                {labels.discard}
            </Button>
            <Button size=ButtonSize::Sm disabled=disabled on:click=move |_| on_apply.run(())>
                {labels.apply}
            </Button>
        </div>
    }
}

/// Le champ ne contient que le nombre ; la devise et la période l'entourent.
#[component]
fn MoneyInput(
    text: RwSignal<String>,
    #[prop(into)] label: String,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into)] on_change: Callback<()>,
    #[prop(into)] on_key: Callback<KeyboardEvent>,
) -> impl IntoView {
    view! {
        <InputGroup>
            <InputGroupAddon>
                <InputGroupText>"$"</InputGroupText>
            </InputGroupAddon>
            <InputGroupInput
                attr:inputmode="decimal"
                attr:value=text.get_untracked()
                prop:value=text
                attr:aria-label=label
                attr:placeholder=move || placeholder.get()
                on:input=move |ev| {
                    text.set(event_target_value(&ev));
                    on_change.run(());
                }
                on:keydown=move |ev| on_key.run(ev)
            />
            <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                <InputGroupText>"/mo"</InputGroupText>
            </InputGroupAddon>
        </InputGroup>
    }
}

/// Un montant, ou deux pour « entre ».
#[component]
fn AmountEditor(props: FilterEditorProps) -> impl IntoView {
    let dual = props.operator.arity == FilterArity::Range;
    let (labels, field) = (props.labels, props.field.clone());
    let stored = props.value.get_untracked().to_values();
    let bound = |at: usize| RwSignal::new(stored.get(at).map(ToString::to_string).unwrap_or_default());
    let (from, to) = (bound(0), bound(1));
    let props = StoredValue::new(props);
    let draft = move || {
        let from = to_number(&from.get_untracked());
        let to = to_number(&to.get_untracked());
        match (dual, from, to) {
            (false, Some(only), _) => only.into(),
            (true, Some(from), Some(to)) => vec![from, to].into(),
            _ => FilterValue::Empty,
        }
    };
    let change = move |()| props.with_value(|props| props.set(draft()));
    let apply = move |()| {
        change(());
        props.with_value(|props| props.commit());
    };
    let cancel = move |()| props.with_value(|props| props.cancel());
    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            apply(());
        }
        "Escape" => {
            ev.prevent_default();
            ev.stop_propagation();
            cancel(());
        }
        _ => {}
    };
    let first = if dual { (labels.range_from)(&field.label) } else { field.label.clone() };
    let last = (labels.range_to)(&field.label);
    let second = dual.then(|| {
        view! {
            <span class=cn!(HELPER, "ps-1")>{labels.range_separator}</span>
            <MoneyInput text=to label=last on_change=change on_key=on_key />
        }
    });
    view! {
        <div class=PANEL>
            <MoneyInput text=from label=first placeholder=field.placeholder.clone() on_change=change on_key=on_key />
            {second}
            <Footer labels=labels on_cancel=cancel on_apply=apply />
        </div>
    }
}

fn lines(raw: &str) -> Vec<String> {
    raw.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect()
}

/// Une liste collée, un terme par ligne. Entrée passe à la ligne ; Ctrl+Entrée valide.
#[component]
fn KeywordList(props: FilterEditorProps) -> impl IntoView {
    let (labels, field) = (props.labels, props.field.clone());
    let text = RwSignal::new(props.value.get_untracked().to_strings().join("\n"));
    let props = StoredValue::new(props);
    let apply = move |()| props.with_value(|props| props.commit_value(lines(&text.get_untracked())));
    let cancel = move |()| props.with_value(|props| props.cancel());
    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" if ev.meta_key() || ev.ctrl_key() => {
            ev.prevent_default();
            apply(());
        }
        "Escape" => {
            ev.prevent_default();
            ev.stop_propagation();
            cancel(());
        }
        _ => {}
    };
    view! {
        <div class=PANEL>
            <Textarea
                attr:rows="4"
                prop:value=text
                attr:aria-label=field.label.clone()
                attr:aria-describedby="c-filters-9-keywords-hint"
                attr:placeholder=field.placeholder.clone()
                on:input=move |ev| {
                    let typed = event_target_value(&ev);
                    props.with_value(|props| props.set(lines(&typed)));
                    text.set(typed);
                }
                on:keydown=on_key
            />
            <span id="c-filters-9-keywords-hint" class=HELPER>
                "One per line"
            </span>
            <Footer labels=labels on_cancel=cancel on_apply=apply />
        </div>
    }
}

/// Un code de six caractères : le dernier valide, et un code incomplet n'entre jamais dans la requête.
#[component]
fn AccessCodeEditor(props: FilterEditorProps) -> impl IntoView {
    let (value, label) = (props.value, props.field.label.clone());
    let props = StoredValue::new(props);
    view! {
        <div class="p-2">
            <InputOTP
                max_length=6
                value=Signal::derive(move || value.with(|value| value.as_str().unwrap_or_default().to_string()))
                attr:aria-label=label
                input_mode="text"
                pattern="^[a-zA-Z0-9]*$"
                on_change=move |next: String| props.with_value(|props| props.set(next.to_uppercase()))
                on_complete=move |next: String| props.with_value(|props| props.commit_value(next.to_uppercase()))
            >
                <InputOTPGroup>
                    <InputOTPSlot index=0 />
                    <InputOTPSlot index=1 />
                    <InputOTPSlot index=2 />
                </InputOTPGroup>
                <InputOTPSeparator />
                <InputOTPGroup>
                    <InputOTPSlot index=3 />
                    <InputOTPSlot index=4 />
                    <InputOTPSlot index=5 />
                </InputOTPGroup>
            </InputOTP>
        </div>
    }
}

/// Des mots de lettres, de chiffres et de tirets, séparés par au moins un point.
fn is_domain(text: &str) -> bool {
    let word = |word: &str| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    text.contains('.') && text.split('.').all(word)
}

/// Un texte refusé tant qu'il n'est pas un domaine : la requête ne reçoit jamais une valeur fausse.
#[component]
fn DomainEditor(props: FilterEditorProps) -> impl IntoView {
    let (labels, field) = (props.labels, props.field.clone());
    let text = RwSignal::new(props.value.get_untracked().as_str().unwrap_or_default().to_string());
    let props = StoredValue::new(props);
    let invalid = Memo::new(move |_| text.with(|text| !text.trim().is_empty() && !is_domain(text.trim())));
    let apply = move |()| {
        let typed = text.get_untracked().trim().to_lowercase();
        if is_domain(&typed) {
            props.with_value(|props| props.commit_value(typed));
        }
    };
    let cancel = move |()| props.with_value(|props| props.cancel());
    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            apply(());
        }
        "Escape" => {
            ev.prevent_default();
            ev.stop_propagation();
            cancel(());
        }
        _ => {}
    };
    view! {
        <div class=PANEL>
            <Input
                attr:value=text.get_untracked()
                prop:value=text
                attr:aria-label=field.label.clone()
                attr:aria-invalid=move || invalid.get().to_string()
                attr:aria-describedby="c-filters-9-domain-hint"
                attr:placeholder=field.placeholder.clone()
                on:input=move |ev| {
                    let typed = event_target_value(&ev);
                    props.with_value(|props| props.set(typed.clone()));
                    text.set(typed);
                }
                on:keydown=on_key
            />
            <span
                id="c-filters-9-domain-hint"
                aria-live="polite"
                class=move || cn!(HELPER, if invalid.get() { "text-destructive" } else { "" })
            >
                {move || if invalid.get() { "Needs a dot, as in acme.com" } else { "example.com" }}
            </span>
            <Footer labels=labels on_cancel=cancel on_apply=apply disabled=invalid />
        </div>
    }
}

/// Le premier terme, puis le nombre des autres.
fn keyword_value(display: &FilterValueDisplay) -> AnyView {
    let [first, others @ ..] = &display.values[..] else { return "none".into_any() };
    let more = (!others.is_empty()).then(|| {
        view! { <span class="text-muted-foreground text-xs tabular-nums">"+" {others.len()}</span> }
    });
    view! {
        <span class="flex items-center gap-1.5">
            {first.to_string()}
            {more}
        </span>
    }
    .into_any()
}

fn amount_text(display: &FilterValueDisplay) -> String {
    match &display.value {
        FilterValue::List(bounds) => {
            let bound = |at: usize| dollars(bounds.get(at).and_then(FilterValue::as_number).unwrap_or_default());
            (display.labels.value_range)(&bound(0), &bound(1))
        }
        FilterValue::Number(value) => dollars(*value),
        _ => "any amount".to_string(),
    }
}

fn schema() -> Vec<FilterField> {
    vec![
        FilterField::new("spend", "Monthly spend")
            .value_type(FilterValueType::Number)
            .default_operator("between")
            .placeholder("0")
            .editor(|props| view! { <AmountEditor props=props /> }.into_any())
            .render_value(|display| amount_text(display).into_any())
            .icon(|| view! { <Icon icon=lucide::BANKNOTE_ICON /> }),
        FilterField::new("keywords", "Keywords")
            .value_type(FilterValueType::Multiselect)
            .default_operator("has_any_of")
            .placeholder("onboarding\nchurn\nrenewal")
            .editor(|props| view! { <KeywordList props=props /> }.into_any())
            .render_value(keyword_value)
            .icon(|| view! { <Icon icon=lucide::TAGS_ICON /> }),
        FilterField::new("accessCode", "Access code")
            .operators([
                FilterOperator::new("is", "is").inverse("is_not"),
                FilterOperator::new("is_not", "is not").inverse("is"),
            ])
            .default_operator("is")
            .editor(|props| view! { <AccessCodeEditor props=props /> }.into_any())
            .render_value(|display| match display.value.as_str().filter(|code| !code.is_empty()) {
                Some(code) => view! { <span class="font-mono tracking-wider">{code.to_string()}</span> }.into_any(),
                None => "any code".into_any(),
            })
            .icon(|| view! { <Icon icon=lucide::KEY_ROUND_ICON /> }),
        FilterField::new("domain", "Domain")
            .default_operator("is")
            .placeholder("acme.com")
            .editor(|props| view! { <DomainEditor props=props /> }.into_any())
            .icon(|| view! { <Icon icon=lucide::GLOBE_ICON /> }),
    ]
}

#[component]
pub fn CFilters9() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["spend"], "between").value(vec![500.0, 2500.0]),
        FilterRule::new("seed-2", ["accessCode"], "is").value("R7K2QX"),
        FilterRule::new("seed-3", ["domain"], "is").value("acme.com"),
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
