//! Déroulement d'un questionnaire : question en cours, réponses, validation, clavier et focus.

use crate::overlay::Slot;
use crate::overlay::dom::{focus, microtask, prop, target_of};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement, HtmlFormElement, HtmlInputElement, KeyboardEvent, Node};
use std::cmp::Ordering;
use std::sync::atomic::{AtomicU32, Ordering as Order};

static NEXT: AtomicU32 = AtomicU32::new(0);

pub(super) fn next_id() -> u32 {
    NEXT.fetch_add(1, Order::Relaxed)
}

/// Raccourcis à une touche qui choisissent une réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnaireShortcuts {
    /// De A à Z.
    Letters,
    /// De 1 à 9.
    Numbers,
}

impl QuestionnaireShortcuts {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Letters => "letters",
            Self::Numbers => "numbers",
        }
    }

    fn keys(self) -> impl Iterator<Item = char> {
        match self {
            Self::Letters => 'A'..='Z',
            Self::Numbers => '1'..='9',
        }
    }

    fn pressed(self, key: &str) -> Option<char> {
        let mut chars = key.chars();
        let key = chars.next().filter(|_| chars.next().is_none())?.to_ascii_uppercase();
        self.keys().find(|own| *own == key)
    }
}

/// État d'une question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestionnaireStatus {
    #[default]
    Unanswered,
    Answered,
    Skipped,
}

impl QuestionnaireStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unanswered => "unanswered",
            Self::Answered => "answered",
            Self::Skipped => "skipped",
        }
    }
}

/// Question annoncée au questionnaire, qui peut ainsi compter les étapes dès le premier affichage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireEntry {
    pub name: String,
    pub disabled: bool,
    pub required: bool,
    /// Réponses, dans l'ordre d'affichage : les raccourcis sont distribués d'après cette liste.
    pub choices: Vec<QuestionnaireAnswer>,
}

impl QuestionnaireEntry {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), disabled: false, required: false, choices: Vec::new() }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn choices<T: Into<QuestionnaireAnswer>>(mut self, choices: impl IntoIterator<Item = T>) -> Self {
        self.choices = choices.into_iter().map(Into::into).collect();
        self
    }
}

/// Réponse annoncée avec sa question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireAnswer {
    pub value: String,
    pub disabled: bool,
}

impl<T: Into<String>> From<T> for QuestionnaireAnswer {
    fn from(value: T) -> Self {
        Self { value: value.into(), disabled: false }
    }
}

/// Avancement du questionnaire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireProgressState {
    /// Rang de la question affichée, à partir de 1 ; 0 tant qu'il n'y en a pas.
    pub current: usize,
    pub total: usize,
    pub first: bool,
    pub last: bool,
}

#[derive(Clone, PartialEq)]
pub(super) struct Step {
    pub name: String,
    pub required: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Aim {
    Question,
    Fault,
}

// ------------------------------------------------------------------ questionnaire

#[derive(Clone, Copy)]
pub(super) struct Root {
    pub entries: Option<Signal<Vec<QuestionnaireEntry>>>,
    pub shortcuts: Option<QuestionnaireShortcuts>,
    pub native: bool,
    pub form: Slot,
    pub items: RwSignal<Vec<Item>>,
    /// Change quand l'arbre de la page change : l'ordre des questions suit celui des éléments.
    pub order: RwSignal<u32>,
    pub own: RwSignal<Option<String>>,
    pub given: Option<Signal<String>>,
    pub on_item: Option<Callback<String>>,
    pub default: StoredValue<Option<String>>,
    pub target: StoredValue<Option<(String, Aim)>>,
}

impl Root {
    pub fn name(self) -> Option<String> {
        self.given.map(|given| given.get()).or_else(|| self.own.get())
    }

    /// Questions affichées et actives, dans l'ordre de la page.
    fn rendered(self) -> Vec<Item> {
        self.order.track();
        let mut items = self.items.get();
        items.retain(|item| !item.disabled.get());
        items.sort_by(|a, b| by_position(a.element, b.element));
        items
    }

    fn steps(self) -> Vec<Step> {
        match self.entries {
            Some(entries) => entries.with(|entries| {
                let enabled = entries.iter().filter(|entry| !entry.disabled);
                enabled.map(|entry| Step { name: entry.name.clone(), required: entry.required }).collect()
            }),
            None => {
                let step = |item: &Item| Step { name: item.name.get_value(), required: item.required.get() };
                self.rendered().iter().map(step).collect()
            }
        }
    }

    fn position(self) -> Option<usize> {
        let name = self.name()?;
        self.steps().iter().position(|step| step.name == name)
    }

    fn active(self) -> Option<Item> {
        let name = self.steps().swap_remove(self.position()?).name;
        self.rendered().into_iter().find(|item| item.is_named(&name))
    }

    pub fn progress(self) -> QuestionnaireProgressState {
        let (total, position) = (self.steps().len(), self.position());
        QuestionnaireProgressState {
            current: position.map_or(0, |position| position + 1),
            total,
            first: position == Some(0),
            last: position.is_some_and(|position| position + 1 == total),
        }
    }

    /// La question affichée est-elle obligatoire ?
    pub fn required(self) -> Option<bool> {
        Some(self.steps()[self.position()?].required)
    }

    pub fn status(self) -> Option<QuestionnaireStatus> {
        self.position()?;
        Some(self.active().map_or(QuestionnaireStatus::Unanswered, |item| item.status.get()))
    }

    fn go(self, name: String, aim: Aim) {
        if untrack(|| self.name()).as_ref() == Some(&name) {
            return;
        }
        self.target.set_value(Some((name.clone(), aim)));
        if self.given.is_none() {
            self.own.set(Some(name.clone()));
        }
        if let Some(changed) = self.on_item {
            changed.run(name);
        }
    }

    fn go_by(self, offset: isize) {
        untrack(|| {
            let Some(position) = self.position() else { return };
            if let Some(step) = position.checked_add_signed(offset).and_then(|at| self.steps().into_iter().nth(at)) {
                self.go(step.name, Aim::Question);
            }
        });
    }

    pub fn previous(self) {
        self.go_by(-1);
    }

    pub fn next(self) {
        untrack(|| match self.active() {
            Some(item) if !self.progress().last => {
                if item.validate() {
                    self.go_by(1);
                } else {
                    item.focus_fault();
                }
            }
            _ => {}
        });
    }

    /// Passe à la question suivante, ou envoie les réponses depuis la dernière.
    fn advance(self) {
        untrack(|| {
            let Some(item) = self.active() else { return };
            if !item.validate() {
                item.focus_fault();
            } else if self.progress().last {
                self.submit();
            } else {
                self.go_by(1);
            }
        });
    }

    pub fn skip(self) {
        untrack(|| {
            let Some(item) = self.active().filter(|item| !item.required.get()) else { return };
            item.chosen.set(Vec::new());
            item.skipped.set(true);
            if self.progress().last {
                microtask(move || self.submit());
            } else {
                self.go_by(1);
            }
        });
    }

    fn submit(self) {
        if let Some(form) = self.form.peek().and_then(|form| form.dyn_into::<HtmlFormElement>().ok()) {
            let _ = form.request_submit();
        }
    }

    /// Vérifie toutes les questions. En cas de défaut, y mène et retient l'envoi.
    pub fn submitted(self, ev: &Event) -> bool {
        untrack(|| {
            let rendered = self.rendered();
            let named = |step: Step| rendered.iter().copied().find(|item| item.is_named(&step.name));
            let Some(item) = self.steps().into_iter().filter_map(named).find(|item| !item.validate()) else {
                return true;
            };
            ev.prevent_default();
            let name = item.name.get_value();
            if self.name().as_ref() == Some(&name) {
                item.focus_fault();
                self.target.set_value(None);
            } else {
                self.go(name, Aim::Fault);
            }
            false
        })
    }

    pub fn reset(self) {
        untrack(|| {
            self.items.get().into_iter().for_each(Item::reset);
            if let Some(name) = first(self.steps(), self.default.get_value()) {
                self.go(name, Aim::Question);
            }
        });
    }

    /// Choisit une question quand il n'y en a plus, et porte le focus sur celle qui vient de s'afficher.
    pub fn follow(self) {
        let last = StoredValue::new(self.given.map(|given| given.get_untracked()));
        Effect::new(move |_| {
            let (name, position, active) = (self.name(), self.position(), self.active());
            let Some(start) = self.steps().into_iter().next() else { return };
            if position.is_none() {
                if self.given.is_none() && name.is_none() {
                    self.own.set(Some(start.name));
                } else {
                    self.go(start.name, Aim::Question);
                }
                return;
            }
            let moved = last.get_value() != name;
            last.set_value(name.clone());
            let aim = match self.target.get_value() {
                Some((target, aim)) if Some(&target) == name.as_ref() => aim,
                _ if self.given.is_some() && moved => Aim::Question,
                _ => return,
            };
            self.target.set_value(None);
            match (active, aim) {
                (Some(item), Aim::Question) => item.focus(),
                (Some(item), Aim::Fault) => item.focus_fault(),
                _ => {}
            }
        });
    }

    pub fn keydown(self, ev: KeyboardEvent) {
        if ev.default_prevented() || ev.is_composing() || ev.key_code() == 229 {
            return;
        }
        let (Some(item), Some(target)) = (untrack(|| self.active()), target_of(&ev)) else { return };
        let (key, command) = (ev.key(), ev.meta_key() || ev.ctrl_key());
        if key == "Enter" && command && !ev.alt_key() && !ev.shift_key() {
            ev.prevent_default();
            if !ev.repeat() {
                self.advance();
            }
            return;
        }
        if command || ev.alt_key() {
            return;
        }
        match key.as_str() {
            "ArrowUp" | "ArrowDown" if item.move_focus(&target, key == "ArrowDown") => ev.prevent_default(),
            "ArrowLeft" | "ArrowRight" if !is_editable(&target) && !is_radio(&target) => {
                ev.prevent_default();
                if ev.repeat() {
                    return;
                }
                if key == "ArrowLeft" {
                    self.previous();
                } else if item.status.get_untracked() != QuestionnaireStatus::Unanswered {
                    self.next();
                }
            }
            "Enter" => {
                let Some(control) = item.control_of(&target) else { return };
                ev.prevent_default();
                if !ev.repeat() && control.is_filled() {
                    self.advance();
                }
            }
            _ => {
                let Some(shortcuts) = self.shortcuts.filter(|_| !is_editable(&target)) else { return };
                let Some(control) = shortcuts.pressed(&key).and_then(|key| item.control_by_key(key)) else { return };
                ev.prevent_default();
                if let Some(input) = control.input().filter(|_| !ev.repeat()) {
                    focus(&input, false);
                    input.click();
                }
            }
        }
    }
}

/// Question voulue si elle existe, sinon la première.
fn first(steps: Vec<Step>, wanted: Option<String>) -> Option<String> {
    wanted
        .filter(|wanted| steps.iter().any(|step| step.name == *wanted))
        .or_else(|| steps.into_iter().next().map(|step| step.name))
}

/// Première question à afficher, tant qu'aucune ne l'est encore.
pub(super) fn start(entries: &[QuestionnaireEntry], wanted: Option<String>) -> Option<String> {
    let enabled = entries.iter().filter(|entry| !entry.disabled);
    first(enabled.map(|entry| Step { name: entry.name.clone(), required: entry.required }).collect(), wanted)
}

// ------------------------------------------------------------------ question

#[derive(Clone, Copy)]
pub(super) struct Item {
    id: u32,
    pub name: StoredValue<String>,
    pub element: Slot,
    pub disabled: Signal<bool>,
    pub required: Signal<bool>,
    pub multiple: Signal<bool>,
    invalid: Signal<bool>,
    pub controls: RwSignal<Vec<Control>>,
    pub chosen: RwSignal<Vec<u32>>,
    skipped: RwSignal<bool>,
    /// L'utilisateur a essayé d'avancer.
    tried: RwSignal<bool>,
    /// Nombre de remises à zéro du formulaire.
    pub resets: RwSignal<u32>,
    defaults: StoredValue<Vec<u32>>,
    pub descriptions: RwSignal<Vec<String>>,
    pub errors: RwSignal<Vec<String>>,
    pub status: Memo<QuestionnaireStatus>,
    pub root: Root,
}

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Item {
    pub fn new(
        root: Root,
        name: String,
        disabled: Signal<bool>,
        required: Signal<bool>,
        multiple: Signal<bool>,
        invalid: Signal<bool>,
    ) -> Self {
        let controls = RwSignal::new(Vec::<Control>::new());
        let chosen = RwSignal::new(Vec::<u32>::new());
        let skipped = RwSignal::new(false);
        let status = Memo::new(move |_| {
            let is_chosen = |control: &Control| !control.disabled.get() && chosen.with(|ids| ids.contains(&control.id));
            if skipped.get() {
                QuestionnaireStatus::Skipped
            } else if controls.get().iter().any(is_chosen) {
                QuestionnaireStatus::Answered
            } else {
                QuestionnaireStatus::Unanswered
            }
        });
        Self {
            id: next_id(),
            name: StoredValue::new(name),
            element: Slot::new(),
            disabled,
            required,
            multiple,
            invalid,
            controls,
            chosen,
            skipped,
            tried: RwSignal::new(false),
            resets: RwSignal::new(0),
            defaults: StoredValue::default(),
            descriptions: RwSignal::default(),
            errors: RwSignal::default(),
            status,
            root,
        }
    }

    fn is_named(self, name: &str) -> bool {
        self.name.with_value(|own| own == name)
    }

    pub fn is_active(self) -> bool {
        !self.disabled.get() && self.root.name().is_some_and(|name| self.is_named(&name))
    }

    fn may_be_empty(self) -> bool {
        self.status.get() == QuestionnaireStatus::Skipped && !self.required.get()
    }

    fn is_settled(self) -> bool {
        self.disabled.get()
            || self.may_be_empty()
            || !self.invalid.get() && self.status.get() == QuestionnaireStatus::Answered
    }

    /// Faut-il signaler un défaut ?
    pub fn is_faulty(self) -> bool {
        !self.disabled.get() && !self.may_be_empty() && (self.invalid.get() || self.tried.get() && !self.is_settled())
    }

    /// Réponses actives, dans l'ordre de la page.
    pub fn answers(self) -> Vec<Control> {
        self.root.order.track();
        let mut controls = self.controls.get();
        controls.retain(|control| !control.disabled.get());
        controls.sort_by(|a, b| by_position(a.element, b.element));
        controls
    }

    /// Touche qui choisit cette réponse.
    pub fn key_of(self, control: u32, value: &str) -> Option<char> {
        let shortcuts = self.root.shortcuts?;
        let position = match self.root.entries {
            Some(entries) => entries.with(|entries| {
                let entry = entries.iter().find(|entry| self.is_named(&entry.name))?;
                entry.choices.iter().filter(|choice| !choice.disabled).position(|choice| choice.value == value)
            }),
            None => {
                let answers = self.answers();
                answers.iter().filter(|own| own.value.is_some()).position(|own| own.id == control)
            }
        };
        shortcuts.keys().nth(position?)
    }

    fn control_by_key(self, key: char) -> Option<Control> {
        let has_key = |control: &Control| {
            let value = control.value.map(|value| value.get_value());
            value.is_some_and(|value| self.key_of(control.id, &value) == Some(key))
        };
        untrack(|| self.answers().into_iter().find(has_key))
    }

    fn control_of(self, element: &Element) -> Option<Control> {
        untrack(|| self.answers()).into_iter().find(|control| control.is(element))
    }

    // -------------------------------------------------------------- réponses

    /// Note une réponse sans revenir sur une question passée.
    pub fn mark(self, control: u32, on: bool) {
        let multiple = self.multiple.get_untracked();
        self.chosen.try_update(|ids| match (on, multiple) {
            (true, true) if ids.contains(&control) => {}
            (true, true) => ids.push(control),
            (true, false) => *ids = vec![control],
            (false, _) => ids.retain(|id| *id != control),
        });
    }

    pub fn choose(self, control: u32, on: bool) {
        self.skipped.set(false);
        self.mark(control, on);
    }

    /// Inscrit une réponse une fois son élément en place, jusqu'à son retrait.
    pub fn register(self, control: Control, chosen_first: bool) {
        Effect::new(move |_| {
            self.controls.update(|controls| controls.push(control));
            if chosen_first {
                self.defaults.update_value(|ids| ids.push(control.id));
                if self.multiple.get_untracked() || self.chosen.with_untracked(Vec::is_empty) {
                    self.mark(control.id, true);
                }
            }
        });
        on_cleanup(move || {
            self.controls.try_update(|controls| controls.retain(|own| own.id != control.id));
            self.defaults.try_update_value(|ids| ids.retain(|id| *id != control.id));
            self.chosen.try_update(|ids| ids.retain(|id| *id != control.id));
        });
    }

    /// Une question qui n'accepte plus qu'une réponse garde la première.
    pub fn keep_one(self) {
        Effect::new(move |before: Option<bool>| {
            let multiple = self.multiple.get();
            if before == Some(true) && !multiple {
                let answers = untrack(|| self.answers());
                self.chosen.update(|ids| {
                    let kept = answers.iter().map(|control| control.id).find(|id| ids.contains(id));
                    *ids = kept.into_iter().collect();
                });
            }
            multiple
        });
    }

    fn reset(self) {
        self.tried.set(false);
        self.skipped.set(false);
        let mut defaults = self.defaults.get_value();
        if !self.multiple.get_untracked() {
            defaults.truncate(1);
        }
        self.chosen.set(defaults);
        self.resets.update(|count| *count += 1);
    }

    fn validate(self) -> bool {
        untrack(|| {
            self.tried.set(true);
            if !self.is_settled() {
                return false;
            }
            if !self.root.native {
                return true;
            }
            let is_refused = |input: &HtmlInputElement| {
                input.will_validate() && !prop(&prop(input, "validity"), "valid").is_truthy()
            };
            let filled = self.answers().into_iter().filter(|control| control.is_filled());
            let refused = filled.filter_map(Control::input).find(is_refused);
            if let Some(input) = &refused {
                focus(input, false);
                input.report_validity();
            }
            refused.is_none()
        })
    }

    // -------------------------------------------------------------- focus

    /// Découvre la question sans attendre la mise à jour de ses attributs : un élément caché ne prend pas le focus.
    fn reveal(self) -> Option<HtmlElement> {
        let element = self.element.peek()?;
        let _ = element.remove_attribute("hidden");
        let _ = element.remove_attribute("inert");
        Some(element)
    }

    fn focus(self) {
        if let Some(element) = self.reveal() {
            focus(&element, false);
        }
    }

    fn focus_fault(self) {
        let Some(element) = self.reveal() else { return };
        let find = |selector: &str| element.query_selector(selector).ok().flatten().and_then(|el| el.dyn_into().ok());
        let target = find("input[data-filled][name]:not(:disabled)")
            .or_else(|| find("input:not([type=hidden]):not(:disabled), textarea:not(:disabled)"))
            .unwrap_or_else(|| element.clone());
        focus(&target, false);
    }

    /// Va à la réponse voisine. Rend faux si la touche doit garder son effet habituel.
    fn move_focus(self, from: &Element, forward: bool) -> bool {
        let answers = untrack(|| self.answers());
        let at = answers.iter().position(|control| control.is(from));
        let is_typing = is_editable(from) && !at.is_some_and(|at| answers[at].is_empty_text());
        let on_question = self.element.peek().is_some_and(|own| *from == *own);
        if answers.is_empty() || is_typing || at.is_none() && !on_question {
            return false;
        }
        let count = answers.len();
        let next = match at {
            Some(at) => (at + if forward { 1 } else { count - 1 }) % count,
            None => {
                let filled = answers.iter().position(|control| control.is_filled());
                filled.unwrap_or(if forward { 0 } else { count - 1 })
            }
        };
        let Some(input) = answers[next].input() else { return false };
        // Entre deux boutons radio, le navigateur s'en charge.
        if at == Some(next) || at.is_some() && is_radio(from) && is_radio(&input) {
            return false;
        }
        focus(&input, false);
        if is_radio(&input) {
            input.click();
        }
        true
    }
}

// ------------------------------------------------------------------ réponse

/// Champ qui porte une réponse : choix à cocher, ou texte libre s'il n'a pas de valeur.
#[derive(Clone, Copy)]
pub(super) struct Control {
    pub id: u32,
    pub element: Slot,
    pub value: Option<StoredValue<String>>,
    pub own_disabled: Signal<bool>,
    pub disabled: Signal<bool>,
}

impl Control {
    pub fn input(self) -> Option<HtmlInputElement> {
        self.element.peek()?.dyn_into().ok()
    }

    fn is(self, element: &Element) -> bool {
        self.element.peek().is_some_and(|own| *element == *own)
    }

    fn is_filled(self) -> bool {
        self.input().is_some_and(|input| match self.value {
            Some(_) => input.checked(),
            None => input.has_attribute("name") && !input.value().trim().is_empty(),
        })
    }

    fn is_empty_text(self) -> bool {
        const TYPED: [&str; 6] = ["email", "password", "search", "tel", "text", "url"];
        self.value.is_none()
            && self.input().is_some_and(|el| TYPED.contains(&el.type_().as_str()) && el.value().trim().is_empty())
    }
}

fn is_editable(element: &Element) -> bool {
    const PRESSED: [&str; 5] = ["button", "checkbox", "radio", "reset", "submit"];
    match element.tag_name().to_ascii_uppercase().as_str() {
        "TEXTAREA" | "SELECT" => true,
        "INPUT" => element.dyn_ref::<HtmlInputElement>().is_some_and(|el| !PRESSED.contains(&el.type_().as_str())),
        _ => prop(element, "isContentEditable").is_truthy(),
    }
}

fn is_radio(element: &Element) -> bool {
    element.dyn_ref::<HtmlInputElement>().is_some_and(|input| input.type_() == "radio")
}

fn by_position(a: Slot, b: Slot) -> Ordering {
    let (Some(a), Some(b)) = (a.get(), b.get()) else { return Ordering::Equal };
    let position = a.compare_document_position(&b);
    if position & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
        Ordering::Less
    } else if position & Node::DOCUMENT_POSITION_PRECEDING != 0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}
