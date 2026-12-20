//! Champ numérique : d'après `number-field.tsx` (MIT, Keenthemes Inc) et le champ numérique de Base UI (MIT).

use super::generated::{
    Label, NumberFieldButtonSize, NumberFieldGroupSize, NumberFieldInputSize, number_field_button_variants,
    number_field_group_variants, number_field_input_variants,
};
use super::misc::Orientation;
use crate::behavior::{Controlled, ElementSlot, VISUALLY_HIDDEN, VISUALLY_HIDDEN_INPUT, auto_id, flag};
use crate::cn;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::number::{NumberFormat, Rules, digit, is_accepted, is_minus, is_plus, to_fixed, validated};
use crate::overlay::dom::{
    Listener, Once, RoundUp, Slot, Timer, active_element, body, cleanup, hold, html, is_ios, is_webkit, listen,
    listen_scroll, listen_touch, microtask, num, supports,
};
use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::leptos_dom::helpers::IntervalHandle;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{
    ClipboardEvent, Event, EventTarget, FocusEvent, HtmlInputElement, KeyboardEvent, MouseEvent, MouseEventInit,
    PointerEvent, WheelEvent,
};
use send_wrapper::SendWrapper;
use std::time::Duration;

/// Taille du champ, reprise par ses parties.
pub type NumberFieldSize = NumberFieldGroupSize;

/// Attente avant la répétition quand un bouton reste enfoncé, puis rythme de celle-ci.
const REPEAT_DELAY: f64 = 400.0;
const REPEAT_EVERY: Duration = Duration::from_millis(60);
/// Au-delà de cette distance, le doigt fait défiler la page au lieu d'appuyer.
const DRIFT: f64 = 8.0;

/// Touches qui changent le pas.
#[derive(Clone, Copy, Default)]
struct Keys {
    alt: bool,
    shift: bool,
}

impl From<&MouseEvent> for Keys {
    fn from(ev: &MouseEvent) -> Self {
        Self { alt: ev.alt_key(), shift: ev.shift_key() }
    }
}

/// Origine d'une valeur : seule la saisie peut dépasser les bornes quand le champ l'accepte.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Typing,
    Step,
}

#[derive(Clone, Copy)]
struct FieldContext {
    id: Signal<Option<String>>,
    size: Signal<NumberFieldSize>,
    input: Slot,
    state: Controlled<Option<f64>>,
    text: RwSignal<String>,
    min: MaybeProp<f64>,
    max: MaybeProp<f64>,
    /// Pas normal, petit pas (Alt) et grand pas (Majuscule).
    steps: Signal<(f64, f64, f64)>,
    snap: bool,
    beyond: bool,
    format: Signal<NumberFormat>,
    locale: MaybeProp<String>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    required: bool,
    scrubbing: RwSignal<bool>,
    on_commit: Option<Callback<Option<f64>>>,
    /// Faux pendant la frappe, pour ne pas réécrire le texte sous les doigts.
    sync: StoredValue<bool>,
    latest: StoredValue<Option<f64>>,
    changed: StoredValue<Option<f64>>,
    pending: StoredValue<bool>,
}

impl FieldContext {
    fn is_off(self) -> bool {
        self.disabled.get_untracked() || self.read_only.get_untracked()
    }

    fn accepts_negative(self) -> bool {
        self.min.get_untracked().is_none_or(|min| min < 0.0)
    }

    fn written(self, value: Option<f64>) -> String {
        let format = self.format.get();
        let format = if self.state.is_controlled() { format.unrounded() } else { format };
        self.locale.with(|locale| format.write(value, locale.as_deref()))
    }

    fn read(self, text: &str) -> Option<f64> {
        let format = self.format.get_untracked();
        self.locale.with_untracked(|locale| format.read(text, locale.as_deref()))
    }

    fn resync(self) {
        let text = untrack(|| self.written(self.state.get_untracked()));
        if self.text.get_untracked() != text {
            self.text.set(text);
        }
    }

    fn step(self, keys: Keys) -> f64 {
        let (step, small, large) = self.steps.get_untracked();
        match keys {
            Keys { alt: true, .. } => small,
            Keys { shift: true, .. } => large,
            _ => step,
        }
    }

    /// Retient une valeur une fois bornée. `way` vaut 1 ou -1 quand elle vient d'un pas.
    fn apply(self, raw: Option<f64>, source: Source, way: Option<f64>, keys: Keys) -> bool {
        let typing = source == Source::Typing;
        let rules = Rules {
            min: self.min.get_untracked(),
            max: self.max.get_untracked(),
            clamp: !(self.beyond && typing),
            snap: way.filter(|_| self.snap).map(|way| way * self.step(keys)),
            small: keys.alt,
        };
        let next = self.format.with_untracked(|format| raw.map(|raw| validated(raw, rules, format)));
        let value = self.state.get_untracked();
        let changed = next != value || typing && (raw != value || !self.sync.get_value());
        if changed {
            self.changed.set_value(next);
            self.state.set(next);
            self.pending.set_value(true);
        }
        self.latest.set_value(self.state.get_untracked());
        if self.sync.get_value() {
            self.resync();
        }
        changed
    }

    fn typed(self, raw: Option<f64>) {
        self.apply(raw, Source::Typing, None, Keys::default());
    }

    fn increment(self, amount: f64, way: f64, current: Option<f64>, keys: Keys) -> bool {
        let next = match current.or(self.latest.get_value()) {
            Some(value) => value + amount * way,
            None => self.min.get_untracked().unwrap_or(0.0).max(0.0),
        };
        self.apply(Some(next), Source::Step, Some(way), keys)
    }

    fn commit(self, value: Option<f64>) {
        self.pending.set_value(false);
        if let Some(on_commit) = self.on_commit {
            on_commit.run(value);
        }
    }

    fn commit_latest(self) {
        self.commit(self.changed.get_value().or(self.latest.get_value()));
    }

    /// Prend en compte un texte saisi mais pas encore validé.
    fn take_text(self, way: f64, keys: Keys) {
        self.sync.set_value(true);
        let parsed = self.read(&self.text.get_untracked());
        if parsed.is_some() {
            self.apply(parsed, Source::Step, Some(way), keys);
            self.latest.set_value(parsed);
        }
    }

    /// Attributs d'état communs à toutes les parties.
    fn marks(self, off: impl Fn() -> bool + Send + Sync + 'static) -> Vec<AnyAttribute> {
        vec![
            custom_attribute("data-disabled", move || flag(off())).into_any_attr(),
            custom_attribute("data-readonly", move || flag(self.read_only.get())).into_any_attr(),
            custom_attribute("data-required", flag(self.required)).into_any_attr(),
            custom_attribute("data-scrubbing", move || flag(self.scrubbing.get())).into_any_attr(),
        ]
    }

    fn own_marks(self) -> Vec<AnyAttribute> {
        self.marks(move || self.disabled.get())
    }
}

/// Champ numérique. Sans `value`, il gère sa valeur lui-même.
#[component]
pub fn NumberField(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ de saisie, à donner au libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<NumberFieldSize>,
    /// Valeur imposée. `None` vide le champ.
    #[prop(into, optional)]
    value: Option<Signal<Option<f64>>>,
    #[prop(into, optional)] default_value: Option<f64>,
    /// Appelé à chaque changement, y compris pendant la frappe.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Option<f64>>>,
    /// Appelé quand le champ perd le focus, ou à la fin d'un geste.
    #[prop(into, optional)]
    on_value_committed: Option<Callback<Option<f64>>>,
    #[prop(into, optional)] min: MaybeProp<f64>,
    #[prop(into, optional)] max: MaybeProp<f64>,
    #[prop(into, default = 1.0.into())] step: Signal<f64>,
    /// Pas avec la touche Alt.
    #[prop(into, default = 0.1.into())]
    small_step: Signal<f64>,
    /// Pas avec la touche Majuscule.
    #[prop(into, default = 10.0.into())]
    large_step: Signal<f64>,
    /// Ramène la valeur à un multiple du pas.
    #[prop(optional)]
    snap_on_step: bool,
    /// Laisse saisir une valeur hors des bornes.
    #[prop(optional)]
    allow_out_of_range: bool,
    /// Change la valeur avec la molette quand le champ a le focus.
    #[prop(optional)]
    allow_wheel_scrub: bool,
    #[prop(into, optional)] format: Signal<NumberFormat>,
    /// Langue, par exemple `"fr-FR"`. Par défaut, celle du navigateur.
    #[prop(into, optional)]
    locale: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] read_only: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] form: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = Controlled::new(move || value.map(|value| value.get()), default_value, on_value_change);
    let field = FieldContext {
        id: auto_id(id),
        size,
        input: Slot::new(),
        state,
        text: RwSignal::new(String::new()),
        min,
        max,
        steps: Signal::derive(move || (step.get(), small_step.get(), large_step.get())),
        snap: snap_on_step,
        beyond: allow_out_of_range,
        format,
        locale,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        read_only: Signal::derive(move || read_only.get().unwrap_or(false)),
        required,
        scrubbing: RwSignal::new(false),
        on_commit: on_value_committed,
        sync: StoredValue::new(true),
        latest: StoredValue::new(state.get_untracked()),
        changed: StoredValue::new(None),
        pending: StoredValue::new(false),
    };
    field.text.set(untrack(|| field.written(state.get_untracked())));
    Effect::new(move |_| {
        let value = field.state.get();
        let text = field.written(value);
        field.latest.set_value(value);
        if field.sync.get_value() && field.text.get_untracked() != text {
            field.text.set(text);
        }
    });
    Effect::new(move |_| {
        let Some(input) = field.input.get().filter(|_| allow_wheel_scrub) else { return };
        let own = input.clone();
        hold(listen_scroll::<WheelEvent>(&input, "wheel", false, move |ev| {
            if field.is_off() || ev.ctrl_key() || active_element().as_ref() != Some(&own) {
                return;
            }
            ev.prevent_default();
            field.sync.set_value(true);
            let keys = Keys::from(&*ev);
            field.increment(field.step(keys), if ev.delta_y() > 0.0 { -1.0 } else { 1.0 }, None, keys);
        }));
    });
    let root = ElementSlot::new();
    let hidden = move || field.state.get().map(num).unwrap_or_default();
    // Remplissage automatique du navigateur.
    let filled = move |ev: Event| {
        if !field.is_off() {
            let next = event_target::<HtmlInputElement>(&ev).value_as_number();
            field.typed(Some(next).filter(|next| !next.is_nan()));
        }
    };
    let focused = move |_| {
        if let Some(input) = field.input.peek() {
            let _ = input.focus();
        }
    };
    forward_attrs(root, move |attrs| {
        view! {
            <div
                data-size=move || size.get().as_str()
                data-slot="number-field"
                class=move || cn!("flex w-full flex-col items-start gap-2", class.get().unwrap_or_default())
                {..field.own_marks()}
                {..attrs}
                {..root.capture()}
            >
                <Provider value=field>{children()}</Provider>
            </div>
            <input
                type="number"
                form=move || form.get()
                name=move || name.get()
                min=move || min.get().map(num)
                max=move || max.get().map(num)
                step=move || num(step.get())
                disabled=move || field.disabled.get()
                required=required
                aria-hidden="true"
                tabindex="-1"
                style=move || if name.get().is_some() { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
                value=hidden
                prop:value=hidden
                on:input=filled
                on:focus=focused
            />
        }
        .into_any()
    })
}

/// Cadre qui réunit le champ et ses boutons.
#[component]
pub fn NumberFieldGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<NumberFieldSize>,
    children: Children,
) -> impl IntoView {
    let field = expect_context::<FieldContext>();
    let size = move || number_field_group_variants(Some(size.get().unwrap_or_else(|| field.size.get())));
    view! {
        <div
            role="group"
            data-slot="number-field-group"
            class=move || cn!(size(), class.get().unwrap_or_default())
            {..field.own_marks()}
        >
            {children()}
        </div>
    }
}

/// Saisie du nombre. Flèches, Origine et Fin changent la valeur.
#[component]
pub fn NumberFieldInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<NumberFieldSize>,
) -> impl IntoView {
    let field = expect_context::<FieldContext>();
    let size = move || {
        number_field_input_variants(Some(match size.get().unwrap_or_else(|| field.size.get()) {
            NumberFieldSize::Sm => NumberFieldInputSize::Sm,
            NumberFieldSize::Default => NumberFieldInputSize::Default,
            NumberFieldSize::Lg => NumberFieldInputSize::Lg,
        }))
    };
    let keyboard = RwSignal::new("numeric");
    Effect::new(move |_| {
        // Sur iPhone, le clavier numérique n'a ni signe moins ni séparateur décimal.
        if is_ios() {
            keyboard.set(if field.min.get().is_some_and(|min| min >= 0.0) { "decimal" } else { "text" });
        }
    });
    let focused_once = StoredValue::new(false);
    let on_focus = move |ev: FocusEvent| {
        if !field.is_off() && !focused_once.get_value() {
            focused_once.set_value(true);
            let input = event_target::<HtmlInputElement>(&ev);
            let end = input.value().encode_utf16().count() as u32;
            let _ = input.set_selection_range(end, end);
        }
    };
    let on_blur = move |_: FocusEvent| {
        // Le navigateur annonce aussi la perte du focus d'un champ qu'on vient de supprimer avec son panneau.
        if field.text.is_disposed() || field.is_off() {
            return;
        }
        let (typed, pending) = (!field.sync.get_value(), field.pending.get_value());
        field.sync.set_value(true);
        let text = field.text.get_untracked();
        if text.trim().is_empty() {
            field.typed(None);
            return field.commit(None);
        }
        let Some(parsed) = field.read(&text) else { return };
        let digits = field.format.with_untracked(|format| format.maximum_fraction_digits);
        let kept = digits.and_then(|digits| to_fixed(parsed, digits.into()).parse().ok()).unwrap_or(parsed);
        let update = field.state.get_untracked() != Some(kept);
        if update {
            field.typed(Some(kept));
        }
        if typed || update || pending {
            field.commit(Some(kept));
        }
        field.resync();
    };
    let on_input = move |ev: Event| {
        let input = event_target::<HtmlInputElement>(&ev);
        let text = input.value();
        field.sync.set_value(false);
        if text.trim().is_empty() {
            field.text.set(text);
            return field.typed(None);
        }
        let format = field.format.get_untracked();
        let marks = field.locale.with_untracked(|locale| format.marks(locale.as_deref()));
        let negative = field.accepts_negative();
        let valid = text.chars().all(|c| {
            digit(c).is_some() || is_minus(c) || is_accepted(c.encode_utf8(&mut [0; 4]), &format, &marks, negative)
        });
        if !valid {
            return input.set_value(&field.text.get_untracked());
        }
        let parsed = field.read(&text);
        field.text.set(text);
        if parsed.is_some() {
            field.typed(parsed);
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || field.is_off() {
            return;
        }
        field.sync.set_value(true);
        let (key, text) = (ev.key(), field.text.get_untracked());
        if passes(field, &ev, &key, &text) {
            return;
        }
        ev.prevent_default();
        ev.stop_propagation();
        let keys = Keys { alt: ev.alt_key(), shift: ev.shift_key() };
        let (min, max) = (field.min.get_untracked(), field.max.get_untracked());
        match key.as_str() {
            "ArrowUp" => field.increment(field.step(keys), 1.0, field.read(&text), keys),
            "ArrowDown" => field.increment(field.step(keys), -1.0, field.read(&text), keys),
            "Home" if min.is_some() => field.apply(min, Source::Step, None, Keys::default()),
            "End" if max.is_some() => field.apply(max, Source::Step, None, Keys::default()),
            _ => return,
        };
        field.commit_latest();
    };
    let on_paste = move |ev: ClipboardEvent| {
        if ev.default_prevented() || field.is_off() {
            return;
        }
        ev.prevent_default();
        let text = ev.clipboard_data().and_then(|data| data.get_data("text/plain").ok()).unwrap_or_default();
        if let Some(parsed) = field.read(&text) {
            field.sync.set_value(false);
            field.typed(Some(parsed));
            field.text.set(text);
        }
    };
    view! {
        <input
            id=move || field.id.get()
            type="text"
            inputmode=move || keyboard.get()
            autocomplete="off"
            spellcheck="false"
            aria-roledescription="Number field"
            required=field.required
            disabled=move || field.disabled.get()
            readonly=move || field.read_only.get()
            class=move || cn!(size(), class.get().unwrap_or_default())
            value=move || field.text.get()
            prop:value=move || field.text.get()
            on:focus=on_focus
            on:blur=on_blur
            on:input=on_input
            on:keydown=on_key
            on:paste=on_paste
            data-slot="number-field-input"
            {..custom_attribute("autocorrect", "off")}
            {..field.own_marks()}
            {..field.input.capture()}
        />
    }
}

/// Vrai si la touche doit suivre son cours normal dans le texte.
fn passes(field: FieldContext, ev: &KeyboardEvent, key: &str, text: &str) -> bool {
    let input = ev.target().and_then(|el| el.dyn_into::<HtmlInputElement>().ok());
    let edge = |of: Result<Option<u32>, JsValue>| of.ok().flatten().map(|at| at as usize);
    let selection = input.and_then(|input| Some((edge(input.selection_start())?, edge(input.selection_end())?)));
    let whole = selection == Some((0, text.encode_utf16().count()));
    let selected = |at: Option<usize>| {
        at.map(|at| text[..at].encode_utf16().count())
            .zip(selection)
            .is_some_and(|(at, (start, end))| (start..end).contains(&at))
    };
    let negative = field.accepts_negative();
    let format = field.format.get_untracked();
    let marks = field.locale.with_untracked(|locale| format.marks(locale.as_deref()));
    let mut accepted = is_accepted(key, &format, &marks, negative);
    let signed = text.contains(is_minus) || text.contains(is_plus);
    if negative && key.contains(is_minus) {
        accepted = !signed || whole || selected(text.find(is_minus));
    }
    if key.contains(is_plus) {
        accepted = !signed || whole || selected(text.find(is_plus));
    }
    // Un seul séparateur, un seul signe de monnaie, un seul pour cent.
    for mark in [&marks.decimal, &marks.currency, &marks.percent].into_iter().flatten() {
        if key == mark {
            accepted = !text.contains(mark.as_str()) || whole || selected(text.find(mark.as_str()));
        }
    }
    let mut chars = key.chars();
    let is_digit = matches!((chars.next().and_then(digit), chars.next()), (Some(_), None));
    let moves = matches!(key, "Backspace" | "Delete" | "ArrowLeft" | "ArrowRight" | "Tab" | "Enter" | "Escape");
    // 229 : composition en cours, par exemple en chinois.
    accepted || is_digit || moves || ev.key_code() == 229 || ev.alt_key() || ev.ctrl_key() || ev.meta_key()
}

// -------------------------------------------------------------------- boutons

/// Bouton maintenu : une action tout de suite, puis en continu après un délai.
#[derive(Clone, Copy)]
struct Press {
    field: FieldContext,
    way: f64,
    delay: Timer,
    repeat: StoredValue<Option<IntervalHandle>>,
    touch: Timer,
    menu: StoredValue<Option<SendWrapper<Listener>>>,
    release: Once,
    state: StoredValue<Pressed>,
}

#[derive(Clone, Default)]
struct Pressed {
    down: bool,
    touching: bool,
    /// Vrai si le clic qui suit l'appui a déjà été compté.
    counted: bool,
    by_finger: bool,
    from: (i32, i32),
    moves: u32,
}

fn by_finger(ev: &PointerEvent) -> bool {
    matches!(ev.pointer_type().as_str(), "touch" | "pen")
}

impl Press {
    fn new(field: FieldContext, way: f64) -> Self {
        let press = Self {
            field,
            way,
            delay: Timer::new(),
            repeat: StoredValue::new(None),
            touch: Timer::new(),
            menu: StoredValue::new(None),
            release: Once::new(),
            state: StoredValue::new(Pressed::default()),
        };
        on_cleanup(move || press.stop());
        press
    }

    /// Le bouton se désactive quand la borne est atteinte.
    fn at_limit(self) -> bool {
        let limit = if self.way > 0.0 { self.field.max } else { self.field.min };
        let value = self.field.state.get();
        value.zip(limit.get()).is_some_and(|(value, limit)| (value - limit) * self.way >= 0.0)
    }

    fn stop(self) {
        self.touch.clear();
        self.delay.clear();
        if let Some(repeat) = self.repeat.try_update_value(Option::take).flatten() {
            repeat.clear();
        }
        self.menu.try_set_value(None);
        self.state.try_update_value(|state| state.moves = 0);
    }

    fn tick(self, keys: Keys) -> bool {
        self.field.increment(self.field.step(keys), self.way, None, keys)
    }

    fn run(self, keys: Keys) {
        self.stop();
        let window = window();
        // Le doigt peut être un peu à côté du bouton : pas de menu contextuel pendant l'appui.
        let menu = listen(&window, "contextmenu", false, |ev: MouseEvent| ev.prevent_default());
        self.menu.set_value(Some(SendWrapper::new(menu)));
        self.release.listen(&window, "pointerup", move |_: PointerEvent| {
            self.state.update_value(|state| state.down = false);
            self.stop();
            self.field.commit_latest();
        });
        if !self.tick(keys) {
            return self.stop();
        }
        self.delay.start(REPEAT_DELAY, move || {
            let tick = move || {
                if !self.tick(keys) {
                    self.stop();
                }
            };
            self.repeat.set_value(set_interval_with_handle(tick, REPEAT_EVERY).ok());
        });
    }

    fn down(self, ev: &PointerEvent) {
        let keys = Keys::from(&**ev);
        self.field.take_text(self.way, keys);
        let finger = by_finger(ev);
        if !finger && let Some(input) = self.field.input.peek() {
            let _ = input.focus();
        }
        self.state.update_value(|state| {
            state.by_finger = finger;
            state.counted = false;
            state.down = true;
            state.from = (ev.client_x(), ev.client_y());
        });
        if !finger {
            ev.prevent_default();
            return self.run(keys);
        }
        // Un appui bref sera compté par le clic, et un défilement ne compte pas.
        self.touch.start(50.0, move || {
            let holds = self.state.with_value(|state| state.down && state.moves < 3);
            if holds {
                self.run(keys);
            } else {
                self.stop();
            }
            self.state.update_value(|state| state.counted = holds);
        });
    }

    fn moved(self, ev: &PointerEvent) {
        if !by_finger(ev) || !self.state.with_value(|state| state.down) {
            return;
        }
        let from = self.state.with_value(|state| state.from);
        self.state.update_value(|state| state.moves += 1);
        if f64::from(from.0 - ev.client_x()).hypot(f64::from(from.1 - ev.client_y())) > DRIFT {
            self.stop();
        }
    }

    /// Clic d'un doigt ou d'un outil d'assistance : celui de la souris est déjà compté.
    fn click(self, ev: &MouseEvent) {
        let (finger, counted) = self.state.with_value(|state| (state.by_finger, state.counted));
        let skip = if finger { counted } else { ev.detail() != 0 };
        if skip || ev.default_prevented() {
            return;
        }
        let keys = Keys::from(ev);
        self.field.take_text(self.way, keys);
        let before = self.field.latest.get_value();
        self.tick(keys);
        let after = self.field.changed.get_value().or(self.field.latest.get_value());
        if after != before {
            self.field.commit(after);
        }
    }
}

fn step_button(
    up: bool,
    class: MaybeProp<String>,
    size: MaybeProp<NumberFieldSize>,
    disabled: MaybeProp<bool>,
    children: Option<Children>,
) -> impl IntoView {
    let field = expect_context::<FieldContext>();
    let press = Press::new(field, if up { 1.0 } else { -1.0 });
    let off = Memo::new(move |_| disabled.get().unwrap_or(false) || field.disabled.get() || press.at_limit());
    let ready = move || !off.get_untracked() && !field.read_only.get_untracked();
    let size = move || {
        number_field_button_variants(Some(match size.get().unwrap_or_else(|| field.size.get()) {
            NumberFieldSize::Sm => NumberFieldButtonSize::Sm,
            NumberFieldSize::Default => NumberFieldButtonSize::Default,
            NumberFieldSize::Lg => NumberFieldButtonSize::Lg,
        }))
    };
    let (slot, label, icon, corners) = if up {
        (
            "number-field-increment",
            "Increase",
            lucide::PLUS_ICON,
            "style-vega:rounded-e-md style-nova:rounded-e-lg style-maia:rounded-e-4xl style-lyra:rounded-e-none style-mira:rounded-e-md style-luma:rounded-e-3xl style-rhea:rounded-e-2xl style-sera:rounded-e-none border-s-0",
        )
    } else {
        (
            "number-field-decrement",
            "Decrease",
            lucide::MINUS_ICON,
            "style-vega:rounded-s-md style-nova:rounded-s-lg style-maia:rounded-s-4xl style-lyra:rounded-s-none style-mira:rounded-s-md style-luma:rounded-s-3xl style-rhea:rounded-s-2xl style-sera:rounded-s-none border-e-0",
        )
    };
    let content = match children {
        Some(children) => children().into_any(),
        None => view! { <Icon icon=icon /> }.into_any(),
    };
    let on_down = move |ev: PointerEvent| {
        if off.get_untracked() {
            ev.prevent_default();
        } else if ready() && ev.button() == 0 && !ev.default_prevented() {
            press.down(&ev);
        }
    };
    let on_up = move |ev: PointerEvent| {
        if by_finger(&ev) {
            press.state.update_value(|state| state.down = false);
        }
    };
    let on_move = move |ev: PointerEvent| {
        if ready() {
            press.moved(&ev);
        }
    };
    let on_enter = move |ev: MouseEvent| {
        let resumes = press.state.with_value(|state| state.down && !state.touching && !state.by_finger);
        if resumes && ready() && !ev.default_prevented() {
            press.run(Keys::from(&ev));
        }
    };
    let on_leave = move |_: MouseEvent| {
        if !press.state.with_value(|state| state.touching) {
            press.stop();
        }
    };
    let on_click = move |ev: MouseEvent| {
        if off.get_untracked() {
            ev.prevent_default();
        } else if ready() {
            press.click(&ev);
        }
    };
    view! {
        <button
            data-slot=slot
            tabindex="-1"
            disabled=move || off.get()
            aria-disabled=move || if off.get() { "true" } else { "false" }
            aria-readonly=move || field.read_only.get().then_some("true")
            aria-label=label
            aria-controls=move || field.id.get()
            style="-webkit-user-select:none;user-select:none"
            class=move || cn!(size(), corners, class.get().unwrap_or_default())
            on:pointerdown=on_down
            on:pointerup=on_up
            on:pointermove=on_move
            on:touchstart=move |_| press.state.update_value(|state| state.touching = true)
            on:touchend=move |_| press.state.update_value(|state| state.touching = false)
            on:mouseenter=on_enter
            on:mouseleave=on_leave
            on:mouseup=on_leave
            on:click=on_click
            type="button"
            {..field.marks(move || off.get())}
        >
            {content}
        </button>
    }
}

/// Bouton qui diminue la valeur. Le maintenir répète l'action.
#[component]
pub fn NumberFieldDecrement(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<NumberFieldSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    step_button(false, class, size, disabled, children)
}

/// Bouton qui augmente la valeur. Le maintenir répète l'action.
#[component]
pub fn NumberFieldIncrement(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<NumberFieldSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    step_button(true, class, size, disabled, children)
}

// ------------------------------------------------------------- glisser du libellé

#[derive(Clone, Copy)]
struct Scrub {
    field: FieldContext,
    vertical: bool,
    sensitivity: f64,
    teleport: Option<f64>,
    area: Slot,
    cursor: Slot,
    /// Le curseur dessiné remplace celui du système, que le navigateur masque pendant le geste.
    drawn: RwSignal<bool>,
    at: RwSignal<(f64, f64)>,
    state: StoredValue<Scrubbed>,
    target: StoredValue<Option<SendWrapper<EventTarget>>>,
    listeners: StoredValue<Vec<SendWrapper<Listener>>>,
    leaving: Timer,
}

#[derive(Clone, Copy, Default)]
struct Scrubbed {
    active: bool,
    moved: bool,
    from: (f64, f64),
    travelled: f64,
}

/// Échelle du zoom au doigt, et bords de la partie visible : gauche, haut, droite, bas.
fn visible_area() -> (f64, [f64; 4]) {
    let read = |of: &JsValue, name: &str| js_sys::Reflect::get(of, &name.into()).unwrap_or(JsValue::UNDEFINED);
    let view = read(&window(), "visualViewport");
    let number = |name: &str| read(&view, name).as_f64();
    let (x, y) = (number("offsetLeft").unwrap_or(0.0), number("offsetTop").unwrap_or(0.0));
    let width = number("width").unwrap_or_else(|| html().client_width().into());
    let height = number("height").unwrap_or_else(|| html().client_height().into());
    (number("scale").unwrap_or(1.0), [x, y, x + width, y + height])
}

impl Scrub {
    fn place(self) {
        if let Some(cursor) = self.cursor.peek() {
            let (x, y) = self.state.get_value().from;
            self.at.set((x - f64::from(cursor.offset_width()) / 2.0, y - f64::from(cursor.offset_height()) / 2.0));
        }
    }

    fn start(self, ev: &PointerEvent) {
        if ev.default_prevented() || self.field.is_off() || ev.button() != 0 {
            return;
        }
        let drawn = ev.pointer_type() != "touch" && !is_webkit();
        if ev.pointer_type() == "mouse" {
            ev.prevent_default();
            if let Some(input) = self.field.input.peek() {
                let _ = input.focus();
            }
        }
        let from = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        self.state.set_value(Scrubbed { active: true, from, ..Scrubbed::default() });
        self.target.set_value(ev.target().map(SendWrapper::new));
        self.field.scrubbing.set(true);
        self.drawn.set(drawn);
        let window = window();
        let moves = listen(&window, "pointermove", true, move |ev: PointerEvent| self.moved(&ev));
        let ends = listen(&window, "pointerup", true, move |_: PointerEvent| self.released());
        self.listeners.set_value(vec![SendWrapper::new(moves), SendWrapper::new(ends)]);
        // Safari affiche un bandeau qui décale la page : il garde le curseur du système.
        if drawn {
            let ask = js_sys::Reflect::get(&body(), &"requestPointerLock".into());
            let asked = ask.and_then(|ask| ask.dyn_into::<js_sys::Function>()).and_then(|ask| ask.call0(&body()));
            spawn_local(async move {
                let locked = match asked {
                    Ok(promise) => wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&promise)).await,
                    Err(error) => Err(error),
                };
                if self.state.try_get_value().is_some_and(|state| state.active) {
                    self.drawn.set(locked.is_ok());
                    self.place();
                }
            });
        }
    }

    fn moved(self, ev: &PointerEvent) {
        if !self.state.get_value().active {
            return;
        }
        ev.prevent_default();
        let (x, y) = (f64::from(ev.movement_x()), f64::from(ev.movement_y()));
        self.follow(x, y);
        let along = if self.vertical { y } else { x };
        self.state.update_value(|state| state.travelled += along);
        if self.state.get_value().travelled.abs() < self.sensitivity {
            return;
        }
        self.state.update_value(|state| {
            state.travelled = 0.0;
            state.moved = true;
        });
        let keys = Keys::from(&**ev);
        let amount = if self.vertical { -along } else { along } * self.field.step(keys);
        if amount != 0.0 {
            self.field.sync.set_value(true);
            self.field.increment(amount.abs(), amount.signum(), None, keys);
        }
    }

    /// Déplace le curseur dessiné, qui ressort de l'autre côté de l'écran.
    fn follow(self, dx: f64, dy: f64) {
        let (Some(cursor), Some(area)) = (self.cursor.peek(), self.area.peek()) else { return };
        let [left, top, right, bottom] = match self.teleport {
            Some(distance) => {
                let bounds = area.get_bounding_client_rect();
                let half = distance / 2.0;
                [bounds.left() - half, bounds.top() - half, bounds.right() + half, bounds.bottom() + half]
            }
            None => visible_area().1,
        };
        let wrap = |at: f64, size: i32, low: f64, high: f64| {
            let (at, half) = (at.round_ties_up(), f64::from(size) / 2.0);
            if at + half < low {
                high - half
            } else if at + half > high {
                low - half
            } else {
                at
            }
        };
        let (x, y) = self.at.get_untracked();
        self.at
            .set((wrap(x + dx, cursor.offset_width(), left, right), wrap(y + dy, cursor.offset_height(), top, bottom)));
    }

    fn released(self) {
        // Firefox ne libère pas toujours le pointeur si on le lui demande tout de suite.
        if supports("-moz-appearance", "none") {
            self.leaving.start(20.0, move || self.end());
        } else {
            self.end();
        }
    }

    fn end(self) {
        document().exit_pointer_lock();
        let moved = self.state.get_value().moved;
        self.state.set_value(Scrubbed::default());
        self.field.scrubbing.set(false);
        self.drawn.set(false);
        self.stop();
        self.field.commit_latest();
        let target = self.target.try_update_value(Option::take).flatten();
        // Sans mouvement, c'était un clic, que le geste a empêché d'arriver.
        if let Some(target) = target.filter(|_| !moved) {
            let options = MouseEventInit::new();
            options.set_bubbles(true);
            options.set_cancelable(true);
            if let Ok(click) = MouseEvent::new_with_mouse_event_init_dict("click", &options) {
                let _ = target.dispatch_event(&click);
            }
        }
    }

    fn stop(self) {
        // Retirés au prochain tour : l'un d'eux peut être en train de s'exécuter.
        if let Some(listeners) = self.listeners.try_update_value(std::mem::take).filter(|all| !all.is_empty()) {
            microtask(move || drop(listeners));
        }
    }
}

/// Libellé du champ. Le faire glisser change la valeur.
#[component]
pub fn NumberFieldScrubArea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] label: Signal<String>,
    /// Sens du geste.
    #[prop(optional)]
    direction: Orientation,
    /// Distance à parcourir, en pixels, pour changer d'un pas.
    #[prop(default = 2.0)]
    pixel_sensitivity: f64,
    /// Largeur de la zone où le curseur tourne en boucle. Par défaut, tout l'écran.
    #[prop(into, optional)]
    teleport_distance: Option<f64>,
) -> impl IntoView {
    let field = expect_context::<FieldContext>();
    let scrub = Scrub {
        field,
        vertical: direction == Orientation::Vertical,
        sensitivity: pixel_sensitivity,
        teleport: teleport_distance,
        area: Slot::new(),
        cursor: Slot::new(),
        drawn: RwSignal::new(false),
        at: RwSignal::new((0.0, 0.0)),
        state: StoredValue::new(Scrubbed::default()),
        target: StoredValue::new(None),
        listeners: StoredValue::new(Vec::new()),
        leaving: Timer::new(),
    };
    on_cleanup(move || scrub.stop());
    Effect::new(move |_| {
        let Some(area) = scrub.area.get().filter(|_| !field.disabled.get() && !field.read_only.get()) else { return };
        // Sans cela, le doigt ferait défiler la page.
        hold(listen_touch(&area, "touchstart", false, |ev| {
            if ev.touches().length() == 1 {
                ev.prevent_default();
            }
        }));
    });
    Effect::new(move |_| {
        if scrub.drawn.get() {
            let mounted = mount_to(body(), move || scrub_cursor(scrub));
            cleanup(move || drop(mounted));
        }
    });
    Effect::new(move |_| {
        if scrub.cursor.get().is_some() {
            scrub.place();
        }
    });
    view! {
        <span
            role="presentation"
            data-slot="number-field-scrub-area"
            style="touch-action:none;-webkit-user-select:none;user-select:none"
            class=move || cn!("flex cursor-ew-resize", class.get().unwrap_or_default())
            on:pointerdown=move |ev| scrub.start(&ev)
            {..field.own_marks()}
            {..scrub.area.capture()}
        >
            <Label class="cursor-ew-resize" html_for=field.id>
                {move || label.get()}
            </Label>
        </span>
    }
}

fn scrub_cursor(scrub: Scrub) -> impl IntoView {
    const ARROW: &str = r#"<path d="M19.5 5.5L6.49737 5.51844V2L1 6.9999L6.5 12L6.49737 8.5L19.5 8.5V12L25 6.9999L19.5 2V5.5Z"></path>"#;
    let place = move || {
        let (x, y) = scrub.at.get();
        // Le zoom au doigt ne doit pas grossir le curseur.
        let scale = 1.0 / visible_area().0;
        format!(
            "position:fixed;top:0;left:0;pointer-events:none;transform:translate3d({}px,{}px,0) scale({})",
            num(x),
            num(y),
            num(scale)
        )
    };
    view! {
        <span
            role="presentation"
            style=place
            class="drop-shadow-[0_1px_1px_#0008] filter"
            {..scrub.field.own_marks()}
            {..scrub.cursor.capture()}
        >
            <svg
                fill="black"
                height="14"
                stroke="white"
                viewBox="0 0 24 14"
                width="26"
                xmlns="http://www.w3.org/2000/svg"
                inner_html=ARROW
            />
        </span>
    }
}
