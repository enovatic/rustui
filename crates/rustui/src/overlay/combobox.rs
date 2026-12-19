//! Moteur de la liste de choix avec recherche : filtre, surbrillance pilotée depuis un champ, étiquettes.

use super::dom::{Once, TYPEABLE, Timer, contains, current_of, focus, is_typeable, node_of, target_of};
use super::filter;
use super::list::{List, ListOptions, Typeahead, stop};
use super::menu::is_near;
use super::parts::{
    Place, QuickToggle, as_button, as_surface, fixed, is_touch, live, lock_behind, mark, modal_backdrop, positioner,
    truth,
};
use super::popup::{Change, Popup, Reason, portal};
use super::position::{Anchor, Options, Position};
use super::select::{Item, single};
use super::{Dismiss, Focus, Forwarded, Press, Slot, dismiss, focus_scope};
use crate::behavior::{Collection, Controlled, ElementSlot, Presence, VISUALLY_HIDDEN_INPUT, auto_id, flag};
use crate::components::field::caret_at_end;
use crate::forward::forward_attrs;
use crate::{As, Choices};
use leptos::attr::any_attribute::AnyAttribute;
use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{
    CompositionEvent, Event, FocusEvent, HtmlElement, HtmlInputElement, InputEvent, KeyboardEvent, MouseEvent, Node,
    PointerEvent,
};

const TYPING: f64 = 750.0;
/// Au doigt, laisse le clavier de l'écran prendre sa place avant d'ouvrir la liste.
const KEYBOARD_SETTLING: f64 = 100.0;

#[derive(Clone, Copy)]
pub(crate) struct Combobox {
    pub popup: Popup,
    pub list: List,
    typeahead: Typeahead,
    toggle: QuickToggle,
    /// Rang, dans la liste complète, de l'élément choisi en dernier.
    selected: RwSignal<Option<usize>>,
    /// Valeurs choisies ; au plus une sans choix multiple.
    pub chosen: Controlled<Vec<String>>,
    pub multiple: bool,
    pub modal: bool,
    /// Liste posée dans la page : toujours parcourable, sans surface à ouvrir.
    pub inline: bool,
    /// État ouvert rapporté au composant ; celui de la surface, sauf en ligne.
    opened: Controlled<bool>,
    auto_highlight: bool,
    pub choices: Signal<Choices>,
    /// Texte du champ.
    pub text: Controlled<String>,
    /// Le texte est la valeur : un élément pressé le remplace et rien n'est marqué comme choisi.
    pub free: bool,
    tracked: bool,
    on_text: Option<Callback<String>>,
    /// Le texte a été modifié depuis l'ouverture : la liste est filtrée.
    changed: RwSignal<bool>,
    /// Recherche figée pendant la fermeture, pour que la liste ne change pas sous les yeux.
    frozen: RwSignal<Option<String>>,
    /// Valeurs qui correspondent à la recherche, dans l'ordre de la liste.
    pub matches: Memo<Vec<String>>,
    /// Le champ est dans la surface, ouverte par un bouton ; sinon c'est lui qui l'ouvre.
    pub inside: RwSignal<bool>,
    input: Slot,
    button: Slot,
    clear: ElementSlot,
    chips: ElementSlot,
    /// Fermetures destinées aux lecteurs d'écran, avant le champ et après la surface.
    before: Slot,
    after: Slot,
    pub id: Signal<Option<String>>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
    side: RwSignal<Option<&'static str>>,
    /// Listes affichées ; aucune quand la surface ne montre qu'un message.
    listed: RwSignal<usize>,
    chip_list: Collection,
    /// Étiquette atteinte au clavier.
    chip: RwSignal<Option<usize>>,
    chooser: Option<Callback<(String, Event)>>,
}

pub(crate) struct ComboboxOptions {
    pub state: Controlled<bool>,
    pub chosen: Controlled<Vec<String>>,
    pub multiple: bool,
    pub modal: bool,
    pub inline: bool,
    pub auto_highlight: bool,
    pub choices: Signal<Choices>,
    pub on_text: Option<Callback<String>>,
    pub id: MaybeProp<String>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
    /// Liste déjà filtrée par le composant, qui remplace la recherche dans les libellés.
    pub filtered: Option<Signal<Vec<String>>>,
    /// Reçoit l'élément pressé à la place du choix habituel.
    pub chooser: Option<Callback<(String, Event)>>,
    /// Identifiant imposé de la liste.
    pub list_id: Option<Signal<Option<String>>>,
    /// Texte du champ, partagé avec le composant qui en dérive sa liste.
    pub text: Option<Controlled<String>>,
    /// Le texte est la valeur : un élément pressé le remplace et rien n'est marqué comme choisi.
    pub free: bool,
    /// Ouvre la liste sur l'élément choisi, et laisse la frappe sur le bouton fermé en choisir un.
    pub tracked: bool,
}

/// Habillage de la surface : sans valeur, celui du combobox.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub portal: Option<&'static str>,
    pub positioner: Option<&'static str>,
    pub positioner_class: &'static str,
    /// Classe d'un élément placé entre le positionneur et la surface.
    pub wrapper: Option<&'static str>,
    /// Voile posé sous la surface.
    pub backdrop: Option<&'static str>,
}

impl Default for Frame {
    fn default() -> Self {
        Self { portal: None, positioner: None, positioner_class: "isolate z-50", wrapper: None, backdrop: None }
    }
}

/// Présent autour de ce qui est rendu dans la surface.
#[derive(Clone, Copy)]
struct InSurface;
/// Présent autour de ce qui est rendu parmi les étiquettes.
#[derive(Clone, Copy)]
struct AmongChips;

/// Recherche en cours, vide quand toute la liste est proposée.
fn wanted(
    (choices, chosen, plain): (Signal<Choices>, Controlled<Vec<String>>, bool),
    (text, changed, frozen): (Controlled<String>, RwSignal<bool>, RwSignal<Option<String>>),
) -> String {
    let query = frozen.get().unwrap_or_else(|| text.get().trim().to_string());
    if plain || changed.get() || query.is_empty() {
        return query;
    }
    // À l'ouverture, le champ contient le choix actuel : ce n'est pas encore une recherche.
    let chosen = chosen.get();
    let label = choices.with(|choices| chosen.first().map_or(String::new(), |value| choices.name(value)));
    let same = !label.is_empty()
        && label.encode_utf16().count() == query.encode_utf16().count()
        && filter::contains(&label, &query);
    if same { String::new() } else { query }
}

impl Combobox {
    pub fn new(options: ComboboxOptions) -> Self {
        let ComboboxOptions {
            state,
            chosen,
            multiple,
            modal,
            inline,
            auto_highlight,
            choices,
            on_text,
            id,
            disabled,
            read_only,
            required,
            filtered,
            chooser,
            list_id,
            text,
            free,
            tracked,
        } = options;
        // En ligne, la liste reste ouverte pour être parcourue ; l'état demandé n'est que rapporté, comme Base UI.
        let mut popup = Popup::new(if inline { Controlled::new(|| Some(true), true, None) } else { state });
        popup.escape_bubbles.set_value(inline);
        popup.escape.set(!inline);
        if let Some(list_id) = list_id {
            popup.surface_id = list_id;
        }
        let (selected, inside) = (RwSignal::new(None), RwSignal::new(true));
        let text = text.unwrap_or_else(|| Controlled::over(RwSignal::new(String::new())));
        let (changed, frozen) = (RwSignal::new(false), RwSignal::new(None));
        let matches = Memo::new(move |_| {
            if let Some(filtered) = filtered {
                return filtered.get();
            }
            let query = wanted((choices, chosen, multiple || free), (text, changed, frozen));
            choices.with(|Choices(all)| {
                all.iter()
                    .filter(|(_, label)| filter::contains(label, &query))
                    .map(|(value, _)| value.clone())
                    .collect::<Vec<_>>()
            })
        });
        let list = List::new(
            popup,
            ListOptions {
                selected: selected.into(),
                keep_on_close: true,
                stays_in_field: true,
                escapes: !auto_highlight,
                field_keys: Signal::derive(move || !inside.get()),
                passive: Signal::derive(move || changed.get() || free && !auto_highlight),
                limit: Some(Signal::derive(move || matches.with(Vec::len))),
                ..ListOptions::default()
            },
        );
        let labels =
            move |()| choices.with_untracked(|Choices(all)| all.iter().map(|(_, label)| label.clone()).collect());
        let on_match = move |i: usize| {
            if let Some((value, _)) = choices.with_untracked(|Choices(all)| all.get(i).cloned()).filter(|_| tracked) {
                chosen.set(single(value));
            }
        };
        let combobox = Self {
            popup,
            list,
            typeahead: Typeahead::with(list, TYPING, Callback::new(labels), Callback::new(on_match)),
            toggle: QuickToggle::new(popup),
            selected,
            chosen,
            multiple,
            modal,
            inline,
            opened: state,
            auto_highlight,
            choices,
            text,
            free,
            tracked,
            on_text,
            changed,
            frozen,
            matches,
            inside,
            input: Slot::new(),
            button: Slot::new(),
            clear: ElementSlot::new(),
            chips: ElementSlot::new(),
            before: Slot::new(),
            after: Slot::new(),
            id: auto_id(id),
            disabled,
            read_only,
            required,
            side: RwSignal::new(None),
            listed: RwSignal::new(0),
            chip_list: Collection::new(),
            chip: RwSignal::new(None),
            chooser,
        };
        let accepts = move |ev: super::Outside| {
            let target = node_of(ev.target());
            let holds = |slot: ElementSlot| slot.get().is_some_and(|el| el.contains(target.as_ref()));
            !combobox.button.holds(target.as_ref()) && !holds(combobox.clear) && !holds(combobox.chips)
        };
        if inline {
            popup.gate.set_value(Some(Callback::new(move |(open, change): (bool, Change)| {
                if state.get_untracked() != open {
                    popup.announce(open, &change);
                    state.set(open);
                }
                false
            })));
        } else {
            dismiss(
                popup,
                Dismiss { touch: Press::Intentional, accepts: Some(Callback::new(accepts)), ..Dismiss::default() },
            );
        }
        lock_behind(popup, Signal::stored(modal));
        popup.on_change(move |open, change| {
            if !change.pending_only && !inline && open != popup.is_open() {
                combobox.before_change(open);
            }
        });
        combobox.follow_parts();
        combobox.follow_choice();
        combobox.follow_matches();
        combobox
    }

    // -------------------------------------------------------------- état

    fn enabled(self) -> bool {
        !self.disabled.get_untracked() && !self.read_only.get_untracked()
    }

    fn query(self) -> String {
        self.frozen.get_untracked().unwrap_or_else(|| self.text.get_untracked().trim().to_string())
    }

    /// Libellé du choix unique, vide sans choix.
    fn label(self) -> String {
        let chosen = self.chosen.get_untracked();
        chosen.first().map_or(String::new(), |value| self.choices.with_untracked(|choices| choices.name(value)))
    }

    pub(crate) fn write(self, text: String) {
        if self.text.get_untracked() != text {
            self.text.set(text.clone());
            if let Some(on_text) = self.on_text {
                on_text.run(text);
            }
        }
    }

    /// Ouvre ou ferme ; sans effet si la liste est déjà dans cet état.
    pub(crate) fn request(self, open: bool, reason: Reason, ev: &Event) {
        if self.opened.get_untracked() != open {
            self.popup.set(open, Change::from(reason, ev));
        }
    }

    fn unhighlight(self) {
        self.selected.set(None);
        self.list.active.set(None);
    }

    fn focus_input(self) {
        if let Some(input) = self.input.peek() {
            focus(&input, false);
        }
    }

    fn before_change(self, open: bool) {
        let Self { changed, frozen, .. } = self;
        let inside = self.inside.get_untracked();
        if open {
            if frozen.get_untracked().is_some() {
                frozen.set(None);
                if self.multiple && inside {
                    changed.set(false);
                    self.write(String::new());
                }
            }
            return;
        }
        if !changed.get_untracked() || self.free {
            return;
        }
        let query = self.query();
        let empty = query.is_empty();
        frozen.set(Some(query));
        if !self.multiple {
            if empty {
                changed.set(false);
            }
        } else if inside {
            self.list.active.set(None);
        } else {
            self.write(String::new());
        }
    }

    /// L'ouverture part du champ, ou du bouton quand le champ est dans la surface.
    fn follow_parts(self) {
        let Self { popup, .. } = self;
        Effect::new(move |_| {
            popup.trigger.set(if self.inside.get() { self.button.get() } else { self.input.get() });
        });
        Effect::new(move |_| {
            if popup.open.get() {
                self.chip.set(None);
            }
        });
        // La liste a quitté l'écran : la recherche est oubliée.
        Effect::new(move |before: Option<bool>| {
            let mounted = popup.mounted.get();
            if before == Some(true) && !mounted {
                self.changed.set(false);
                self.frozen.set(None);
                self.list.active.set(None);
                if self.free {
                    return mounted;
                }
                let outside = !self.multiple && !self.inside.get_untracked();
                self.write(if outside { self.label() } else { String::new() });
            }
            mounted
        });
    }

    fn follow_choice(self) {
        if self.free {
            return;
        }
        Effect::new(move |_| {
            let chosen = self.chosen.get();
            let all = self.choices.get();
            if self.popup.open.get() {
                return;
            }
            let last = if self.multiple { chosen.last() } else { chosen.first() };
            let rank = last.filter(|_| self.tracked).and_then(|last| all.0.iter().position(|(value, _)| value == last));
            if self.selected.get_untracked() != rank {
                self.selected.set(rank);
            }
        });
        Effect::new(move |before: Option<(Vec<String>, Choices)>| {
            let now = (self.chosen.get(), self.choices.get());
            let Some(before) = before else { return now };
            let outside = !self.multiple && !self.inside.get_untracked();
            let other_items = before.1 != now.1 && !self.changed.get_untracked();
            if outside && (before.0 != now.0 || other_items) {
                self.write(self.label());
            }
            now
        });
    }

    fn follow_matches(self) {
        Effect::new(move |_| {
            let count = self.matches.with(Vec::len);
            let active = self.list.active.get();
            if self.popup.open.get() && active.is_some_and(|active| active >= count) {
                self.list.active.set(None);
            }
        });
    }

    /// Texte tapé dans le champ, par opposition à un remplissage automatique.
    fn typed(self, text: &str) {
        if !text.trim().is_empty() {
            self.changed.set(true);
            if self.auto_highlight {
                self.list.active.set(Some(0));
            }
        }
    }

    // -------------------------------------------------------------- choix

    pub fn is_chosen(self, value: &str) -> bool {
        self.chosen.get().iter().any(|other| other == value)
    }

    fn commit(self, value: String, ev: &Event) {
        let link = target_of(ev).and_then(|el| el.closest("a").ok().flatten()).and_then(|a| a.get_attribute("href"));
        if let Some(link) = link.filter(|link| !link.is_empty()) {
            if link.starts_with('#') {
                self.request(false, Reason::Item, ev);
            }
            return;
        }
        if let Some(chooser) = self.chooser {
            chooser.run((value, ev.clone()));
            return;
        }
        if self.multiple {
            let mut all = self.chosen.get_untracked();
            match all.iter().position(|other| *other == value) {
                Some(at) => drop(all.remove(at)),
                None => all.push(value),
            }
            self.chosen.set(all);
            let text = self.input.peek().and_then(|el| el.dyn_into::<HtmlInputElement>().ok()).map(|el| el.value());
            if text.is_none_or(|text| text.trim().is_empty()) {
                return;
            }
            if self.inside.get_untracked() {
                self.write(String::new());
            } else {
                self.request(false, Reason::Item, ev);
            }
            return;
        }
        if self.changed.get_untracked() && !self.free {
            self.frozen.set(Some(self.query()));
        }
        let label = self.choices.with_untracked(|choices| choices.name(&value));
        self.chosen.set(single(value));
        if self.free || !self.inside.get_untracked() {
            self.write(label);
        }
        self.request(false, Reason::Item, ev);
    }

    /// Choisit l'élément en surbrillance ; `false` s'il n'y en a pas.
    fn commit_active(self) -> bool {
        let Some(active) = self.list.active.get_untracked() else { return false };
        if let Some(el) = self.list.element_at(active) {
            el.click();
        }
        true
    }

    fn remove(self, at: usize) {
        let mut all = self.chosen.get_untracked();
        if at < all.len() {
            all.remove(at);
            self.chosen.set(all);
        }
    }

    /// Choix posé par le navigateur, par sa valeur ou son libellé.
    pub fn fill(self, typed: &str) {
        if self.free {
            if self.enabled() {
                self.write(typed.to_string());
            }
            return;
        }
        let same = |text: &str| text.to_lowercase() == typed.to_lowercase();
        let found = self.choices.with_untracked(|Choices(all)| {
            all.iter().find(|(value, label)| same(value) || same(label)).map(|(value, _)| value.clone())
        });
        if let Some(value) = found.filter(|_| self.enabled() && !self.multiple) {
            self.chosen.set(single(value));
        }
    }

    /// Reçoit le focus à la place du champ masqué du formulaire.
    pub fn take_focus(self) {
        let target = if self.inside.get_untracked() { self.button } else { self.input };
        if let Some(target) = target.peek().or_else(|| self.button.peek()) {
            focus(&target, false);
        }
    }

    // -------------------------------------------------------------- attributs

    fn controls(self) -> Signal<Option<String>> {
        let id = self.popup.controls();
        Signal::derive(move || id.get().filter(|_| self.listed.get() > 0))
    }

    fn shown_side(self) -> Signal<Option<String>> {
        Signal::derive(move || self.side.get().filter(|_| self.popup.mounted.get()).map(str::to_string))
    }

    fn is_empty(self) -> bool {
        self.matches.with(Vec::is_empty)
    }

    fn active_id(self) -> Option<String> {
        let active = self.list.active.get().filter(|_| self.popup.open.get())?;
        Some(format!("{}-{active}", self.id.get()?))
    }
}

/// Fermeture annoncée par les lecteurs d'écran, qui n'ont pas de touche Échap à portée.
fn dismiss_button(combobox: Combobox, slot: Slot) -> AnyView {
    view! {
        <span
            {..slot.capture()}
            role="button"
            aria-label="Dismiss"
            style=VISUALLY_HIDDEN_INPUT
            on:click=move |ev| combobox.request(false, Reason::Close, &ev)
        ></span>
    }
    .into_any()
}

// ------------------------------------------------------------------ champ

pub(crate) struct Field {
    pub slot: &'static str,
    pub class: Signal<String>,
    pub id: MaybeProp<String>,
    pub disabled: Signal<bool>,
    /// Touches traitées avant celles de la liste, qui les reçoit ensuite.
    pub keys: Option<Callback<KeyboardEvent>>,
    /// Rôle de la liste annoncé par `aria-haspopup`.
    pub popup: &'static str,
    /// Texte affiché à la place de celui que la liste retient.
    pub shown: MaybeProp<String>,
}

/// Champ de recherche, avec les attributs reçus par le composant qui l'entoure.
pub(crate) fn input(combobox: Combobox, field: Field, element: ElementSlot, attrs: Vec<AnyAttribute>) -> AnyView {
    let Combobox { popup, list, text, input, inside, .. } = combobox;
    let field_popup = field.popup;
    let within = use_context::<InSurface>().is_some() || combobox.inline;
    let among_chips = use_context::<AmongChips>().is_some();
    if inside.get_untracked() != within {
        inside.set(within);
    }
    // Dans la surface d'un Cascader, le texte de départ ou imposé par l'appelant reste affiché.
    if !combobox.free && !(within && combobox.chooser.is_some()) {
        text.set(if within || combobox.multiple { String::new() } else { combobox.label() });
    }
    let disabled = Signal::derive(move || combobox.disabled.get() || field.disabled.get());
    let enabled = move || combobox.enabled() && !disabled.get_untracked();
    let own_id = auto_id(MaybeProp::default());
    let id = move || field.id.get().or_else(|| if within { own_id.get() } else { combobox.id.get() });
    let composing = RwSignal::new(None::<String>);
    caret_at_end(element);
    let (touching, delay) = (StoredValue::new(false), Timer::new());
    let open = move || flag(combobox.opened.get());
    let shown = move || field.shown.get().or_else(|| composing.get()).unwrap_or_else(|| text.get());
    // En ligne, la surbrillance s'efface quand le champ perd le focus et revient avec lui.
    let left_at = StoredValue::new(None::<usize>);
    let on_blur = move |_: FocusEvent| {
        // Retirer de la page le champ qui a le focus déclenche aussi cet événement : la liste n'existe alors plus.
        let active = list.active.try_get_untracked().flatten();
        if combobox.inline && !combobox.auto_highlight && active.is_some() {
            left_at.set_value(active);
            list.go(None);
        }
    };
    let on_focus = move |_: FocusEvent| {
        if let Some(at) = left_at.get_value() {
            left_at.set_value(None);
            if at < combobox.matches.with_untracked(Vec::len) {
                list.go(Some(at));
            }
        }
    };
    let when = |on: Signal<bool>| move || on.get().then_some("true");

    let press = move |ev: MouseEvent| {
        list.trigger_click(&ev);
        if !enabled() || ev.button() != 0 || combobox.free {
            return;
        }
        if touching.get_value() && !within && !popup.is_open() {
            let change = Change::from(Reason::Press, &ev);
            delay.start(KEYBOARD_SETTLING, move || {
                if !popup.is_open() {
                    popup.set(true, change);
                }
            });
        } else {
            combobox.request(true, Reason::Press, &ev);
        }
    };
    let on_input = move |ev: Event| {
        let value = event_target_value(&ev);
        let kind = ev.dyn_ref::<InputEvent>().map(InputEvent::input_type).unwrap_or_default();
        let by_hand = composing.get_untracked().is_some() || !matches!(kind.as_str(), "" | "insertReplacementText");
        let was_open = popup.is_open();
        let blank = value.trim().is_empty();
        if composing.get_untracked().is_some() {
            composing.set(Some(value.clone()));
        } else {
            if by_hand {
                combobox.typed(&value);
            }
            combobox.write(value.clone());
            // L'appelant peut refuser le texte : le champ montre alors celui qu'il a gardé.
            let kept = text.get_untracked();
            if kept != value
                && let Some(el) = target_of(&ev).and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
            {
                el.set_value(&kept);
            }
            if value.is_empty()
                && !within
                && !combobox.multiple
                && !combobox.free
                && !combobox.chosen.get_untracked().is_empty()
            {
                combobox.chosen.set(Vec::new());
            }
        }
        if value.is_empty() && combobox.free && !within {
            combobox.request(false, Reason::Other, &ev);
        }
        let keep = combobox.auto_highlight && (composing.get_untracked().is_none() || !blank);
        if enabled() && !blank && by_hand {
            combobox.request(true, Reason::Other, &ev);
            if !combobox.auto_highlight {
                combobox.unhighlight();
            }
        }
        if was_open && !keep && list.active.get_untracked().is_some() {
            combobox.unhighlight();
        }
    };
    let on_composed = move |ev: CompositionEvent| {
        let value = event_target_value(&ev);
        composing.set(None);
        combobox.typed(&value);
        combobox.write(value);
    };
    let on_key = move |ev: KeyboardEvent| {
        if let Some(keys) = field.keys {
            keys.run(ev.clone());
        }
        let was_open = popup.is_open();
        touching.set_value(false);
        if enabled() && !(ev.ctrl_key() || ev.shift_key() || ev.alt_key() || ev.meta_key()) {
            combobox.input_key(&ev, among_chips);
        }
        // Une touche qui vient de fermer la liste ne la parcourt plus.
        if combobox.enabled() && was_open == popup.is_open() {
            list.trigger_key(&ev);
        }
    };
    view! {
        {move || (popup.open.get() && (!within || combobox.modal)).then(|| dismiss_button(combobox, combobox.before))}
        <input
            {..element.capture()}
            {..input.capture()}
            type="text"
            role="combobox"
            id=id
            autocomplete="off"
            spellcheck="false"
            {..custom_attribute("autocorrect", "off")}
            autocapitalize="none"
            aria-autocomplete="list"
            aria-haspopup=(!combobox.inline).then_some(field_popup)
            aria-expanded=move || popup.open.get().to_string()
            aria-controls=combobox.controls()
            aria-activedescendant=move || combobox.active_id()
            aria-readonly=when(combobox.read_only)
            aria-required=when(combobox.required)
            required=move || combobox.free && combobox.required.get()
            disabled=move || disabled.get()
            readonly=move || combobox.read_only.get()
            data-disabled=move || flag(disabled.get())
            data-readonly=move || flag(combobox.read_only.get())
            data-popup-open=open
            data-pressed=open
            data-popup-side=combobox.shown_side()
            data-list-empty=move || flag(combobox.is_empty())
            data-slot=field.slot
            class=move || field.class.get()
            prop:value=shown
            value=shown
            on:pointerenter=move |ev: PointerEvent| list.trigger_pointer(&ev)
            on:mousedown=press
            on:click=move |ev: MouseEvent| {
                list.trigger_click(&ev);
                if !popup.is_open() {
                    popup.touch.set(is_touch(&ev));
                }
            }
            on:input=on_input
            on:compositionstart=move |ev: CompositionEvent| composing.set(Some(event_target_value(&ev)))
            on:compositionend=on_composed
            on:keydown=on_key
            on:focus=on_focus
            on:blur=on_blur
            on:pointerdown=move |ev: PointerEvent| {
                touching.set_value(ev.pointer_type() == "touch");
                list.trigger_pointer(&ev);
            }
            {..attrs}
        />
    }
    .into_any()
}

impl Combobox {
    fn input_key(self, ev: &KeyboardEvent, among_chips: bool) {
        let Self { popup, list, .. } = self;
        let Some(input) = current_of(ev).and_then(|el| el.dyn_into::<HtmlInputElement>().ok()) else { return };
        let key = ev.key();
        match key.as_str() {
            "Home" => {
                stop(ev);
                let _ = input.set_selection_range(0, 0);
                input.set_scroll_left(0);
                return;
            }
            "End" => {
                stop(ev);
                let end = u32::try_from(input.value().encode_utf16().count()).unwrap_or(u32::MAX);
                let _ = input.set_selection_range(end, end);
                input.set_scroll_left(input.scroll_width() - input.client_width());
                return;
            }
            // Une liste en ligne déclarée ouverte garde son choix : Échap ferme alors ce qui la contient.
            "Escape" if !if self.inline { self.opened.get_untracked() } else { popup.mounted.get_untracked() } => {
                self.write(String::new());
                if !self.chosen.get_untracked().is_empty() {
                    self.chosen.set(Vec::new());
                    // Sans surface, la touche remonte aux surfaces parentes.
                    if !self.inline {
                        ev.stop_propagation();
                    }
                }
                return;
            }
            _ => {}
        }
        if among_chips && self.chips_key(ev, &input) {
            return;
        }
        if ev.which() == 229 || key != "Enter" || !self.opened.get_untracked() {
            return;
        }
        if list.active.get_untracked().is_none() {
            // Le formulaire peut alors être envoyé.
            if !self.inline {
                self.request(false, Reason::Other, ev);
            }
            return;
        }
        stop(ev);
        self.commit_active();
    }

    /// Touches qui passent du champ aux étiquettes. `true` si la touche a retiré la dernière étiquette.
    fn chips_key(self, ev: &KeyboardEvent, input: &HtmlInputElement) -> bool {
        let shown = self.chip_list.elements();
        let count = self.chosen.get_untracked().len();
        let key = ev.key();
        let before = self.chip.get_untracked();
        if key == "Backspace" && input.value().is_empty() && before.is_none() && count > 0 {
            self.unhighlight();
            self.remove(shown.len().min(count).max(1) - 1);
            return true;
        }
        let at_start = input.selection_start().ok().flatten().unwrap_or(0) == 0;
        let next = match (before, key.as_str()) {
            (Some(at), "ArrowLeft") => {
                ev.prevent_default();
                at.checked_sub(1)
            }
            (Some(at), "ArrowRight") => {
                ev.prevent_default();
                Some(at + 1).filter(|next| *next < shown.len())
            }
            (None, "ArrowLeft") if at_start && count > 0 => {
                ev.prevent_default();
                shown.len().checked_sub(1)
            }
            _ => None,
        };
        self.chip.set(next);
        match next.and_then(|next| shown.get(next)) {
            Some(chip) => focus(chip, false),
            None if before.is_some() => self.focus_input(),
            None => {}
        }
        false
    }
}

// ------------------------------------------------------------------ bouton d'ouverture

pub(crate) fn trigger(
    combobox: Combobox,
    render: As,
    id: MaybeProp<String>,
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let Combobox { popup, inside, toggle, typeahead, button, .. } = combobox;
    let disabled = Signal::derive(move || combobox.disabled.get() || disabled.get());
    let enabled = move || combobox.enabled() && !disabled.get_untracked();
    let released = Once::new();
    // Relâcher ailleurs annule l'ouverture.
    let release = move |ev: MouseEvent| {
        let Some(trigger) = button.peek() else { return };
        let target = node_of(ev.target());
        if !contains(Some(&trigger), target.as_ref())
            && !popup.floating.holds(target.as_ref())
            && !is_near(&trigger, &ev)
        {
            combobox.request(false, Reason::Cancel, &ev);
        }
    };
    let open = mark(move || popup.open.get());
    // Le serveur ne sait pas encore où se trouve le champ de saisie : il le suppose dans la surface.
    let live = live();
    let within = move || !live.get() || inside.get();
    let inner = move |value: &'static str| Signal::derive(move || within().then(|| value.to_string()));
    let kind = move || Some(if within() { "dialog" } else { "listbox" }.to_string());
    let tabindex = move || Some(if within() { "0" } else { "-1" }.to_string());
    let required = move || (within() && combobox.required.get()).then(|| "true".to_string());
    let own_id = move || id.get().or_else(|| combobox.id.get().filter(|_| within()));
    let placeholder = render
        .given("data-placeholder")
        .unwrap_or_else(|| mark(move || !combobox.free && combobox.chosen.get().is_empty()));
    let render = as_button(render.attrs([("tabindex", Signal::derive(tabindex))]), disabled)
        .replace_attrs([
            ("id", Signal::derive(own_id)),
            ("role", inner("combobox")),
            ("aria-haspopup", Signal::derive(kind)),
            ("aria-expanded", truth(move || popup.open.get())),
            ("aria-controls", combobox.controls()),
            ("aria-required", Signal::derive(required)),
            ("data-placeholder", placeholder),
            ("data-list-empty", mark(move || combobox.is_empty())),
            ("data-popup-side", combobox.shown_side()),
            ("data-popup-open", open),
            ("data-pressed", open),
        ])
        .on(ev::pointerdown, move |ev: PointerEvent| toggle.pointer.set_value(ev.pointer_type()))
        .on(ev::mousedown, move |ev: MouseEvent| {
            if !enabled() {
                return;
            }
            let within = inside.get_untracked();
            if !toggle.pointer.with_value(|kind| kind == "touch") {
                combobox.focus_input();
                if !within {
                    ev.prevent_default();
                }
            }
            if within && !popup.is_open() {
                released.listen::<MouseEvent>(&document(), "mouseup", release);
            }
            toggle.down(&ev);
        })
        .on(ev::click, move |ev: MouseEvent| {
            if enabled() {
                toggle.click(&ev);
            }
        })
        .on(ev::keydown, move |ev: KeyboardEvent| {
            toggle.pointer.set_value(String::new());
            if !enabled() {
                return;
            }
            if matches!(ev.key().as_str(), "ArrowDown" | "ArrowUp") {
                stop(&ev);
                combobox.request(true, Reason::Navigation, &ev);
                combobox.focus_input();
            } else if !popup.is_open() && !combobox.multiple && !combobox.free {
                typeahead.key(&ev);
            }
        })
        .with(button.capture());
    let control = ElementSlot::new();
    let render = render.with(control.capture());
    forward_attrs(control, move |attrs| attrs.into_iter().fold(render, As::with).view(Some(children)))
}

// ------------------------------------------------------------------ surface

pub(crate) fn content(
    combobox: Combobox,
    surface: impl Fn() -> As + Send + Sync + 'static,
    place: Place,
    anchor: Option<Slot>,
    frame: Frame,
    children: ChildrenFn,
) -> impl IntoView {
    let Combobox { popup, inside, input, .. } = combobox;
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    forwarded.wrap(portal(popup, frame.portal, move || {
        provide_context(combobox);
        provide_context(InSurface);
        let position = combobox.position(place, anchor);
        let role = move || Some(if inside.get() { "dialog" } else { "presentation" }.to_string());
        let surface = surface()
            .attrs([
                ("role", Signal::derive(role)),
                ("data-empty", mark(move || combobox.is_empty())),
                ("data-base-ui-focusable", Signal::stored(None)),
            ])
            .on(ev::focusin, move |ev: FocusEvent| {
                let target = node_of(ev.target());
                let own = current_of(&ev).is_some_and(|el| target.as_ref() == Some(el.as_ref()));
                let in_list = target.as_ref().and_then(|node| node.dyn_ref::<HtmlElement>()).is_some_and(|el| {
                    let id = popup.surface_id.get_untracked();
                    id.is_some_and(|id| el.closest(&format!("[id='{id}']")).ok().flatten().is_some())
                });
                if !popup.touch.get_untracked() && (own || in_list) {
                    combobox.focus_input();
                }
            });
        let inner = children();
        let surface = as_surface(popup, position, surface).view(Some(Box::new(move || inner)));
        let blocking = Signal::derive(move || !inside.get() || combobox.modal);
        let focus = Focus {
            modal: blocking,
            field: Signal::derive(move || !inside.get()),
            disabled: Signal::derive(move || !popup.mounted.get()),
            target: Some(input),
            back: inside.into(),
            previous: Some(combobox.before),
            next: Some(combobox.after),
            ..Focus::default()
        };
        let surface = focus_scope(popup, focus, surface);
        Effect::new(move |_| {
            let Some(el) = popup.floating.get() else { return };
            let _ = if combobox.is_empty() {
                el.set_attribute("data-empty", "")
            } else {
                el.remove_attribute("data-empty")
            };
        });
        let blocked = Signal::derive(move || popup.mounted.get() && combobox.modal);
        let content = view! {
            {surface}
            {move || blocking.get().then(|| dismiss_button(combobox, combobox.after))}
        }
        .into_any();
        let content = match frame.wrapper {
            Some(class) => view! { <div class=class>{content}</div> }.into_any(),
            None => content,
        };
        let placed = positioner(popup, position, frame.positioner_class, content);
        let placed = match frame.positioner {
            Some(slot) => placed.add_any_attr(custom_attribute("data-slot", slot)).into_any(),
            None => placed.into_any(),
        };
        view! {
            {frame.backdrop.map(|slot| backdrop(popup, slot))}
            {modal_backdrop(popup, position, blocked, Slot::new(), Some(popup.trigger))}
            {placed}
        }
        .into_any()
    }))
}

fn backdrop(popup: Popup, slot: &'static str) -> AnyView {
    view! {
        <div
            role="presentation"
            data-slot=slot
            data-open=move || flag(popup.open.get())
            data-closed=move || flag(!popup.open.get())
            hidden=move || !popup.mounted.get()
            style="user-select:none;-webkit-user-select:none"
        ></div>
    }
    .into_any()
}

impl Combobox {
    fn position(self, place: Place, anchor: Option<Slot>) -> Position {
        let popup = self.popup;
        let target = move || {
            let el = anchor.and_then(Slot::get).or_else(|| popup.trigger.get());
            el.filter(|_| popup.mounted.get()).map(Anchor::Element)
        };
        let position = Position::new(popup.floating, popup.side, target, move || Options {
            other_axis: false,
            keep_side: true,
            ..place.options()
        });
        Effect::new(move |_| self.side.set(Some(position.side.get().as_str())));
        on_cleanup(move || {
            self.side.try_set(None);
        });
        position
    }

    /// Attributs et comportement de la liste.
    pub fn as_list(self, render: As) -> As {
        let Self { popup, list, inside, .. } = self;
        let active = move || self.active_id().filter(|_| inside.get());
        self.listed.update(|count| *count += 1);
        on_cleanup(move || {
            self.listed.try_update(|count| *count = count.saturating_sub(1));
        });
        render
            .attrs([
                ("id", popup.surface_id),
                ("role", fixed("listbox")),
                ("tabindex", fixed("-1")),
                ("aria-orientation", fixed("vertical")),
                ("aria-multiselectable", Signal::stored(self.multiple.then(|| "true".to_string()))),
                ("aria-activedescendant", Signal::derive(active)),
                ("data-base-ui-focusable", fixed("")),
                ("data-empty", mark(move || self.is_empty())),
            ])
            .on(ev::keydown, move |ev: KeyboardEvent| {
                if !self.enabled() {
                    return;
                }
                if ev.key() == "Enter" {
                    if self.commit_active() {
                        stop(&ev);
                    }
                } else {
                    list.key_down(&ev);
                }
            })
            .on(ev::pointermove, move |_: PointerEvent| list.surface_pointer_move())
    }
}

// ------------------------------------------------------------------ éléments

pub(crate) fn item(combobox: Combobox, render: As, value: String, disabled: Signal<bool>) -> Item {
    item_at(combobox, render, value, disabled, None)
}

/// Élément d'une liste fenêtrée, dont le rang ne se déduit pas des éléments rendus.
pub(crate) fn item_at(
    combobox: Combobox,
    render: As,
    value: String,
    disabled: Signal<bool>,
    index: Option<usize>,
) -> Item {
    let Combobox { list, .. } = combobox;
    let slot = ElementSlot::new();
    let member = list.items.join(slot, value.clone());
    let rank = Memo::new(move |_| index.or_else(|| member.index()));
    let highlighted = Memo::new(move |_| {
        let active = list.active.get();
        active.is_some() && rank.get() == active
    });
    let value = StoredValue::new(value);
    let chosen = Memo::new(move |_| !combobox.free && value.with_value(|value| combobox.is_chosen(value)));
    // Relâcher sur l'élément ne compte que si l'appui a commencé ailleurs ; sinon c'est un clic.
    let pressed = StoredValue::new(false);
    let usable = move || !disabled.get_untracked() && !combobox.read_only.get_untracked();
    let id = move || Some(format!("{}-{}", combobox.id.get()?, rank.get()?));
    let render = render
        .attrs([
            ("id", Signal::derive(id)),
            ("role", fixed("option")),
            ("aria-selected", Signal::derive(move || (!combobox.free).then(|| chosen.get().to_string()))),
            ("aria-disabled", Signal::derive(move || disabled.get().then(|| "true".to_string()))),
            ("data-highlighted", mark(move || highlighted.get())),
            ("data-selected", mark(move || chosen.get())),
            ("data-disabled", mark(move || disabled.get())),
        ])
        .on(ev::mousemove, move |ev: MouseEvent| {
            if let Some(el) = current_of(&ev) {
                list.item_move(&el);
            }
        })
        .on(ev::pointerleave, move |ev: PointerEvent| list.item_leave(&ev))
        // Le champ garde le focus.
        .on(ev::pointerdown, move |ev: PointerEvent| {
            pressed.set_value(true);
            ev.prevent_default();
        })
        .on(ev::mousedown, move |ev: MouseEvent| ev.prevent_default())
        .on(ev::mouseup, move |ev: MouseEvent| {
            let started_here = pressed.try_update_value(std::mem::take).unwrap_or(false);
            if usable() && ev.button() == 0 && !started_here && highlighted.get_untracked() {
                combobox.commit(value.get_value(), &ev);
            }
        })
        .on(ev::click, move |ev: MouseEvent| {
            if usable() {
                combobox.commit(value.get_value(), &ev);
            }
        })
        .with(slot.capture());
    Item { render, chosen: chosen.into(), slot }
}

// ------------------------------------------------------------------ effacement

/// Bouton qui vide le champ et le choix, présent seulement quand il y a un choix.
pub(crate) fn clear(
    combobox: Combobox,
    render: impl Fn() -> As + Send + Sync + 'static,
    disabled: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let Combobox { popup, clear, .. } = combobox;
    let visible =
        Signal::derive(
            move || {
                if combobox.free { !combobox.text.get().is_empty() } else { !combobox.chosen.get().is_empty() }
            },
        );
    let presence = Presence::new(visible, clear);
    let disabled = Signal::derive(move || combobox.disabled.get() || disabled.get());
    let empty = move |ev: MouseEvent| {
        if disabled.get_untracked() || combobox.read_only.get_untracked() {
            return;
        }
        ev.prevent_default();
        combobox.write(String::new());
        if !combobox.free {
            combobox.chosen.set(Vec::new());
        }
        combobox.unhighlight();
        combobox.focus_input();
    };
    move || {
        presence.mounted.get().then(|| {
            let children = children.clone();
            let off = move |phase: fn(Presence) -> Option<&'static str>| mark(move || phase(presence).is_some());
            as_button(render().attrs([("tabindex", fixed("-1"))]), disabled)
                .attrs([
                    ("data-visible", mark(move || visible.get())),
                    ("data-popup-open", mark(move || popup.open.get())),
                    ("data-starting-style", off(Presence::starting)),
                    ("data-ending-style", off(Presence::ending)),
                ])
                .on(ev::mousedown, |ev: MouseEvent| ev.prevent_default())
                .on(ev::click, empty)
                .with(clear.capture())
                .view(Some(Box::new(move || children())))
        })
    }
}

// ------------------------------------------------------------------ étiquettes

/// Éléments qui gardent pour eux l'appui : ailleurs dans le cadre, il donne le focus au champ.
fn is_interactive(node: Option<Node>, frame: &HtmlElement) -> bool {
    let Some(el) = node.and_then(|node| node.dyn_into::<leptos::web_sys::Element>().ok()) else { return false };
    let selector = format!("button,a[href],[role=\"button\"],select,[tabindex]:not([tabindex=\"-1\"]),{TYPEABLE}");
    el != **frame && (is_typeable(&el) || el.closest(&selector).ok().flatten().is_some())
}

/// Cadre qui contient les étiquettes et le champ.
pub(crate) fn chips(combobox: Combobox, render: As, anchor: Option<Slot>, children: Children) -> impl IntoView {
    let filled = move || (combobox.multiple && !combobox.chosen.get().is_empty()).then(|| "toolbar".to_string());
    let mut render = render
        .attrs([("role", Signal::derive(filled))])
        .on(ev::mousedown, move |ev: MouseEvent| {
            let Some(frame) = current_of(&ev) else { return };
            if combobox.read_only.get_untracked() || is_interactive(node_of(ev.target()), &frame) {
                return;
            }
            ev.prevent_default();
            if !combobox.disabled.get_untracked() {
                combobox.focus_input();
                combobox.request(true, Reason::Press, &ev);
            }
        })
        .with(combobox.chips.capture());
    if let Some(anchor) = anchor {
        render = render.with(anchor.capture());
    }
    provide_context(AmongChips);
    render.view(Some(children))
}

/// Façon de retirer une étiquette. Par défaut, la valeur de même rang quitte la sélection.
#[derive(Clone, Copy, Default)]
pub(crate) struct ChipRemoval {
    /// Remplace tout le geste.
    pub instead: Option<Callback<()>>,
    /// Reçoit la valeur de même rang, à retirer soi-même.
    pub take: Option<Callback<String>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Chip {
    combobox: Combobox,
    removal: ChipRemoval,
    member: crate::behavior::Member,
}

/// Étiquette d'une valeur choisie.
pub(crate) fn chip(combobox: Combobox, render: As, removal: ChipRemoval) -> (Chip, As) {
    let slot = ElementSlot::new();
    let chip = Chip { combobox, removal, member: combobox.chip_list.join(slot, String::new()) };
    let when = |on: Signal<bool>| Signal::derive(move || on.get().then(|| "true".to_string()));
    let render = render
        .attrs([
            ("tabindex", fixed("-1")),
            ("aria-disabled", when(combobox.disabled)),
            ("aria-readonly", when(combobox.read_only)),
            ("data-disabled", mark(move || combobox.disabled.get())),
        ])
        .on(ev::keydown, move |ev: KeyboardEvent| {
            if let Some(on_remove) = removal.instead.filter(|_| matches!(ev.key().as_str(), "Backspace" | "Delete")) {
                on_remove.run(());
            } else if combobox.enabled() {
                chip.key(&ev);
            }
        })
        .with(slot.capture());
    (chip, render)
}

impl Chip {
    fn discard(self, at: usize) {
        let value = self.combobox.chosen.get_untracked().get(at).cloned();
        match self.removal.take.zip(value) {
            Some((take, value)) => take.run(value),
            None => self.combobox.remove(at),
        }
    }

    fn key(self, ev: &KeyboardEvent) {
        let combobox = self.combobox;
        let Some(at) = untrack(|| self.member.index()) else { return };
        let key = ev.key();
        let next = match key.as_str() {
            "ArrowLeft" => {
                ev.prevent_default();
                at.checked_sub(1)
            }
            "ArrowRight" => {
                ev.prevent_default();
                Some(at + 1).filter(|next| *next < combobox.chip_list.elements().len())
            }
            "Backspace" | "Delete" => {
                let count = combobox.chosen.get_untracked().len();
                stop(ev);
                combobox.unhighlight();
                self.discard(at);
                if at + 1 >= count { count.checked_sub(2) } else { Some(at) }
            }
            "Enter" | " " => {
                stop(ev);
                None
            }
            "ArrowDown" | "ArrowUp" => {
                stop(ev);
                combobox.request(true, Reason::Navigation, ev);
                None
            }
            _ if key.chars().count() == 1 && !(ev.ctrl_key() || ev.meta_key() || ev.alt_key()) => None,
            _ => Some(at),
        };
        combobox.chip.set(next);
        let go = move || match next.and_then(|next| combobox.chip_list.elements().into_iter().nth(next)) {
            Some(chip) => focus(&chip, false),
            None => combobox.focus_input(),
        };
        if !matches!(key.as_str(), "Backspace" | "Delete") {
            return go();
        }
        // L'étiquette retirée quitte la page avant que le focus ne passe à la suivante.
        spawn_local(async move {
            tick().await;
            go();
        });
    }

    /// Bouton qui retire la valeur.
    pub fn remove_button(self, render: As) -> As {
        let Self { combobox, removal, .. } = self;
        let remove = move |ev: &Event| {
            let Some(at) = untrack(|| self.member.index()).filter(|_| combobox.enabled()) else { return false };
            let value = combobox.chosen.get_untracked().get(at).cloned();
            let rank =
                combobox.matches.with_untracked(|matches| matches.iter().position(|v| Some(v) == value.as_ref()));
            if rank.is_some() && combobox.list.active.get_untracked() == rank {
                combobox.list.active.set(None);
            }
            self.discard(at);
            combobox.focus_input();
            ev.stop_propagation();
            true
        };
        render
            .replace_attrs([
                ("tabindex", fixed("-1")),
                ("aria-disabled", truth(move || combobox.disabled.get() || combobox.read_only.get())),
                ("data-disabled", mark(move || combobox.disabled.get())),
            ])
            .on(ev::mousedown, |ev: MouseEvent| ev.prevent_default())
            .on(ev::click, move |ev: MouseEvent| match removal.instead {
                Some(on_remove) => on_remove.run(()),
                None => drop(remove(&ev)),
            })
            .on(ev::keydown, move |ev: KeyboardEvent| {
                if matches!(ev.key().as_str(), "Enter" | " ") && remove(&ev) {
                    ev.prevent_default();
                }
            })
    }
}
