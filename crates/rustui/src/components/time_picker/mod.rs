//! Sélecteur d'heure : d'après `time-picker.tsx` (MIT, Keenthemes Inc).

mod column;
mod labels;
mod parts;
mod time;

pub use column::*;
pub use labels::*;
pub use parts::*;
pub use time::*;

use super::picker::{FormField, form_field, on_form_reset};
use super::popover::Popover;
use crate::behavior::{Controlled, ElementSlot, auto_id};
use crate::overlay::dom::Slot;
use leptos::context::Provider;
use leptos::prelude::*;
use time::{TimeGrid, step_values};

type Text = Signal<Option<String>>;

/// Ce que visait le dernier choix dans une colonne, et l'heure obtenue une fois ramenée dans les bornes.
#[derive(Clone, Copy)]
struct Goal {
    target: TimePickerTime,
    result: TimePickerTime,
}

#[derive(Clone, Copy)]
struct Ctx {
    id: Text,
    state: Controlled<Option<String>>,
    /// Heure retenue.
    time: Memo<Option<TimePickerTime>>,
    /// Choix en attente de confirmation.
    draft: RwSignal<Option<Option<TimePickerTime>>>,
    /// Ce que montrent les colonnes : le choix en attente, sinon l'heure retenue.
    display: Memo<Option<TimePickerTime>>,
    grid: Memo<TimeGrid>,
    first_enabled: Memo<Option<TimePickerTime>>,
    hour_cycle: Signal<TimePickerHourCycle>,
    granularity: Signal<TimePickerGranularity>,
    period_position: Signal<TimePickerPeriodPosition>,
    labels: StoredValue<TimePickerLabels>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    invalid: Signal<bool>,
    require_confirm: Signal<bool>,
    required: Signal<bool>,
    fade: Signal<bool>,
    label: MaybeProp<String>,
    labelled_by: MaybeProp<String>,
    described_by: MaybeProp<String>,
    open: Controlled<bool>,
    /// Déclencheur ou champ : là où va le focus quand le formulaire refuse une valeur vide.
    focus_target: ElementSlot,
    columns: ElementSlot,
    goal: StoredValue<Option<Goal>>,
}

fn ctx() -> Ctx {
    expect_context::<Ctx>()
}

impl Ctx {
    fn raw(self) -> Option<String> {
        self.state.get().filter(|value| !value.is_empty())
    }

    fn labels(self) -> TimePickerLabels {
        self.labels.get_value()
    }

    fn format(self, time: TimePickerTime) -> String {
        let context = TimePickerFormatContext {
            hour_cycle: self.hour_cycle.get(),
            granularity: self.granularity.get(),
            period_position: self.period_position.get(),
            labels: self.labels(),
        };
        (context.labels.format_value)(&time, &context)
    }

    /// Nom du panneau, quand aucun libellé ne le donne.
    fn panel_name(self) -> Option<String> {
        let unnamed = self.labelled_by.read().is_none();
        unnamed.then(|| self.label.get().unwrap_or_else(|| self.labels().panel.to_string()))
    }

    fn id_of(self, part: &str) -> Option<String> {
        Some(format!("{}-{part}", self.id.get()?))
    }

    fn editable(self) -> bool {
        !self.disabled.get() && !self.read_only.get()
    }

    fn set_open(self, open: bool) {
        if !(open && self.disabled.get_untracked()) {
            self.open.set(open);
        }
    }

    /// Retient une heure, sans passer par l'attente.
    fn commit(self, time: Option<TimePickerTime>) {
        self.draft.set(None);
        let value = time.map(|time| format_time_value(&time, self.granularity.get_untracked()));
        if value != untrack(|| self.raw()) {
            self.state.set(value);
        }
    }

    /// Retient une heure, ou la met en attente si une confirmation est demandée.
    fn select(self, time: Option<TimePickerTime>) {
        if !untrack(|| self.editable()) {
            return;
        }
        if self.require_confirm.get_untracked() { self.draft.set(Some(time)) } else { self.commit(time) }
    }

    fn confirm(self) {
        self.confirm_draft(self.draft.get_untracked());
    }

    fn confirm_draft(self, draft: Option<Option<TimePickerTime>>) {
        if let Some(time) = draft {
            self.commit(time);
        }
        if self.open.get_untracked() {
            self.set_open(false);
        }
    }

    /// Choisit l'heure courante, ramenée au pas qui précède : 14:38 par quarts d'heure donne 14:30.
    fn pick_now(self) {
        let now = js_sys::Date::new_0();
        let granularity = self.granularity.get_untracked();
        let minutes = if granularity == TimePickerGranularity::Hour { 0 } else { now.get_minutes() };
        let seconds = if granularity == TimePickerGranularity::Second { now.get_seconds() } else { 0 };
        let time = TimePickerTime::new(now.get_hours(), minutes, seconds);
        let found = untrack(|| {
            self.grid.with(|grid| {
                let index = grid.floor(time.seconds());
                grid.walk(index, 1, false).or_else(|| grid.walk(index - 1, -1, false))
            })
        });
        if found.is_some() {
            self.select(found);
        }
    }

    /// Première colonne utilisable.
    fn first_list(self) -> Option<leptos::web_sys::HtmlElement> {
        self.columns.get().and_then(|columns| column::lists(&columns).into_iter().next())
    }
}

/// État et actions du sélecteur, rendus par [`use_time_picker`].
#[derive(Clone, Copy)]
pub struct TimePickerApi(Ctx);

impl TimePickerApi {
    /// Valeur retenue, telle qu'elle est émise.
    pub fn value(self) -> Option<String> {
        self.time().map(|time| format_time_value(&time, self.0.granularity.get()))
    }

    pub fn time(self) -> Option<TimePickerTime> {
        self.0.time.get()
    }

    pub fn is_open(self) -> bool {
        self.0.open.get()
    }

    pub fn set_open(self, open: bool) {
        self.0.set_open(open);
    }

    /// Retient une valeur telle quelle, sans la ramener au pas ni attendre de confirmation.
    pub fn set_value(self, value: Option<&str>) {
        self.0.commit(value.and_then(parse_time_value));
    }

    /// Même effet que [`TimePickerNow`].
    pub fn now(self) {
        self.0.pick_now();
    }

    /// Même effet que [`TimePickerClear`].
    pub fn clear(self) {
        self.0.select(None);
    }

    /// Retient le choix en attente et ferme le panneau.
    pub fn confirm(self) {
        self.0.confirm();
    }
}

/// État et actions du sélecteur, à l'intérieur d'un [`TimePicker`].
pub fn use_time_picker() -> TimePickerApi {
    TimePickerApi(ctx())
}

/// Sélecteur d'heure.
///
/// Sans enfants, il affiche un bouton et le panneau qui s'ouvre dessous. La valeur est un texte `HH:mm`, ou `HH:mm:ss` à la
/// seconde, toujours sur 24 heures ; `None` si elle est vide. La racine n'a pas d'élément à elle : `label`, `labelled_by`,
/// `described_by` et `id` vont au bouton ou au champ.
#[component]
pub fn TimePicker(
    /// Valeur imposée. Sans cette prop, le sélecteur gère la sienne.
    #[prop(into, optional)]
    value: Option<Signal<Option<String>>>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    /// Ouverture imposée. Sans cette prop, le sélecteur gère la sienne.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Affichage sur 12 ou 24 heures. La valeur reste sur 24 heures.
    #[prop(into, default = TimePickerHourCycle::H24.into())]
    hour_cycle: Signal<TimePickerHourCycle>,
    #[prop(into, default = TimePickerGranularity::Minute.into())] granularity: Signal<TimePickerGranularity>,
    #[prop(into, default = TimePickerPeriodPosition::End.into())] period_position: Signal<TimePickerPeriodPosition>,
    #[prop(into, default = 1.into())] hour_step: Signal<u32>,
    #[prop(into, default = 1.into())] minute_step: Signal<u32>,
    #[prop(into, default = 1.into())] second_step: Signal<u32>,
    /// Première heure possible, comprise. Après `max`, la fenêtre passe minuit.
    #[prop(into, optional)]
    min: MaybeProp<String>,
    /// Dernière heure possible, comprise.
    #[prop(into, optional)]
    max: MaybeProp<String>,
    /// Exclut des heures une à une, d'après la valeur et l'heure.
    #[prop(into, optional)]
    is_time_disabled: Option<Callback<(String, TimePickerTime), bool>>,
    /// Les choix attendent le bouton OK ; fermer le panneau les abandonne.
    #[prop(into, default = false.into())]
    require_confirm: Signal<bool>,
    /// Estompe le haut et le bas d'une colonne tant que des lignes y restent cachées.
    #[prop(into, default = true.into())]
    fade: Signal<bool>,
    #[prop(into, default = false.into())] disabled: Signal<bool>,
    #[prop(into, default = false.into())] read_only: Signal<bool>,
    #[prop(into, default = false.into())] invalid: Signal<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du formulaire, s'il n'entoure pas le sélecteur.
    #[prop(into, optional)]
    form: MaybeProp<String>,
    #[prop(into, default = false.into())] required: Signal<bool>,
    /// Identifiant du bouton ou du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] labelled_by: MaybeProp<String>,
    #[prop(into, optional)] described_by: MaybeProp<String>,
    #[prop(default = DEFAULT_TIME_PICKER_LABELS)] labels: TimePickerLabels,
    /// Texte du bouton par défaut tant que la valeur est vide.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Classes du bouton par défaut.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let initial = default_value.filter(|value| !value.is_empty());
    let state = Controlled::new(move || value.map(|value| value.get()), initial.clone(), on_value_change);
    let time = Memo::new(move |_| state.get().as_deref().and_then(parse_time_value));
    let draft = RwSignal::new(None::<Option<TimePickerTime>>);
    let bound = |text: MaybeProp<String>| {
        text.get().as_deref().and_then(parse_time_value).map(|time| TimePickerTime::seconds(time))
    };
    let grid = Memo::new(move |_| {
        let granularity = granularity.get();
        TimeGrid {
            hours: step_values(hour_step.get(), 24),
            minutes: match granularity {
                TimePickerGranularity::Hour => vec![0],
                _ => step_values(minute_step.get(), 60),
            },
            seconds: match granularity {
                TimePickerGranularity::Second => step_values(second_step.get(), 60),
                _ => vec![0],
            },
            min: bound(min),
            max: bound(max),
            granularity,
            is_disabled: is_time_disabled,
        }
    });
    let ctx = Ctx {
        id: auto_id(id),
        state,
        time,
        draft,
        display: Memo::new(move |_| draft.get().unwrap_or_else(|| time.get())),
        grid,
        first_enabled: Memo::new(move |_| grid.with(TimeGrid::first)),
        hour_cycle,
        granularity,
        period_position,
        labels: StoredValue::new(labels),
        disabled,
        read_only,
        invalid,
        require_confirm,
        required,
        fade,
        label,
        labelled_by,
        described_by,
        open: Controlled::new(move || open.get(), default_open, on_open_change),
        focus_target: ElementSlot::new(),
        columns: ElementSlot::new(),
        goal: StoredValue::new(None),
    };
    // Chaque ouverture et chaque fermeture abandonnent le choix en attente, même décidées par la page.
    Effect::watch(
        move || ctx.open.get(),
        move |open, before, _| {
            if before.is_some_and(|before| before != open) {
                draft.set(None);
            }
        },
        false,
    );
    let field = Slot::new();
    on_form_reset(field, move || ctx.commit(initial.as_deref().and_then(parse_time_value)));
    let has_field = Memo::new(move |_| name.get().is_some() || required.get());
    let hidden = move || {
        let written =
            move || ctx.time.get().map(|time| format_time_value(&time, ctx.granularity.get())).unwrap_or_default();
        let target = move || ctx.focus_target.get().filter(|el| el.is_connected()).or_else(|| ctx.first_list());
        let value = Signal::derive(written);
        form_field(field, FormField { data_slot: "time-picker-field", name, form, value, required, disabled }, target)
    };
    view! {
        <Provider value=ctx>
            <Popover
                open=Signal::derive(move || Some(ctx.open.get()))
                on_open_change=move |open| ctx.set_open(open)
            >
                {match children {
                    Some(children) => children(),
                    None => {
                        view! {
                            <TimePickerTrigger class=class placeholder=placeholder />
                            <TimePickerContent />
                        }
                            .into_any()
                    }
                }}
            </Popover>
            {move || has_field.get().then(hidden)}
        </Provider>
    }
}
