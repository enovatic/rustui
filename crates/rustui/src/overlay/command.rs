//! Moteur de la palette de commandes : recherche, tri par pertinence et sélection au clavier.
//!
//! Le comportement suit cmdk (MIT, Paco Coursey), y compris l'ordre des éléments dans le document : le tri porte sur
//! les éléments affichés au moment de la frappe, et un élément qui réapparaît reprend sa place d'origine.

use super::Slot;
use super::dom::{Frame, active_element, cleanup, focus, hold, query_all, set_style};
use super::parts::{Text, fixed, mark, truth};
use super::score::score;
use crate::As;
use crate::behavior::{Controlled, Values, auto_id, in_browser};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{
    Element, HtmlElement, KeyboardEvent, MouseEvent, Node, PointerEvent, ResizeObserver, ScrollIntoViewOptions,
    ScrollLogicalPosition,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const GROUP: &str = r#"[cmdk-group=""]"#;
const GROUP_ITEMS: &str = r#"[cmdk-group-items=""]"#;
const GROUP_CHILD: &str = r#"[cmdk-group-items=""] > *"#;
const HEADING: &str = r#"[cmdk-group-heading=""]"#;
const USABLE: &str = r#"[cmdk-item=""]:not([aria-disabled="true"])"#;
const SELECTED: &str = r#"[cmdk-item=""][aria-selected="true"]"#;

static NEXT: AtomicU32 = AtomicU32::new(0);

fn next_id() -> u32 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Note d'un élément pour une recherche : valeur, recherche, mots-clés. Zéro le masque.
pub(crate) type Filter = Arc<dyn Fn(&str, &str, &[String]) -> f64 + Send + Sync>;

#[derive(Clone)]
pub(crate) struct CommandOptions {
    /// Sans filtre, l'appelant choisit lui-même les éléments affichés.
    pub filtered: bool,
    pub filter: Option<Filter>,
    pub looping: bool,
    /// Ctrl+N, J, P et K parcourent aussi la liste.
    pub letter_keys: bool,
    /// Le survol sélectionne l'élément.
    pub hover_selects: bool,
}

/// Élément de la palette.
#[derive(Clone, Copy)]
struct Entry {
    id: u32,
    group: Option<u32>,
    value: RwSignal<String>,
    keywords: StoredValue<Vec<String>>,
    slot: Slot,
    disabled: Signal<bool>,
    /// Toujours affiché, l'élément ne compte pas parmi les résultats.
    forced: bool,
    choose: Callback<()>,
}

/// Résultat de la recherche en cours.
#[derive(Clone, Default)]
struct Found {
    scores: HashMap<u32, f64>,
    groups: HashSet<u32>,
    count: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct Command {
    pub query: RwSignal<String>,
    /// Valeur de l'élément sélectionné, vide pour aucun.
    value: Controlled<String>,
    found: RwSignal<Found>,
    entries: StoredValue<Vec<Entry>>,
    /// Éléments, groupes et séparateurs, dans l'ordre où l'appelant les a écrits.
    parts: StoredValue<Vec<(u32, Slot)>>,
    queued: StoredValue<bool>,
    options: StoredValue<CommandOptions>,
    input: Slot,
    root: Slot,
    list: Slot,
    content: Slot,
    list_id: Signal<Option<String>>,
    input_id: Signal<Option<String>>,
    label_id: Signal<Option<String>>,
    active_id: RwSignal<Option<String>>,
}

/// Groupe qui contient les éléments, et s'il reste toujours affiché.
#[derive(Clone, Copy)]
struct InGroup {
    id: u32,
    forced: bool,
}

fn reveal(el: &Element) {
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    el.scroll_into_view_with_scroll_into_view_options(&options);
}

fn closest(el: &Element, selector: &str) -> Option<Element> {
    el.closest(selector).ok().flatten()
}

impl Command {
    pub fn new(value: Controlled<String>, options: CommandOptions) -> Self {
        let id = || auto_id(MaybeProp::default());
        let command = Self {
            query: RwSignal::new(String::new()),
            value,
            found: RwSignal::new(Found::default()),
            entries: StoredValue::new(Vec::new()),
            parts: StoredValue::new(Vec::new()),
            queued: StoredValue::new(false),
            options: StoredValue::new(options),
            input: Slot::new(),
            root: Slot::new(),
            list: Slot::new(),
            content: Slot::new(),
            list_id: id(),
            input_id: id(),
            label_id: id(),
            active_id: RwSignal::new(None),
        };
        Effect::new(move |_| {
            value.get();
            command.later(move || command.active_id.set(command.selected().map(|el| el.id())));
        });
        command
    }

    /// Exécute une action une fois l'affichage à jour, sauf si la palette a disparu entre-temps.
    fn later(self, action: impl FnOnce() + 'static) {
        if !in_browser() {
            return;
        }
        spawn_local(async move {
            tick().await;
            if !self.entries.is_disposed() {
                action();
            }
        });
    }

    fn is_filtering(self) -> bool {
        self.options.with_value(|o| o.filtered) && self.query.with(|query| !query.is_empty())
    }

    fn usable(self) -> Vec<HtmlElement> {
        self.content.peek().map(|list| query_all(&list, USABLE)).unwrap_or_default()
    }

    fn selected(self) -> Option<HtmlElement> {
        query_all(&*self.content.peek()?, SELECTED).into_iter().next()
    }

    fn entry_of(self, el: &HtmlElement) -> Option<Entry> {
        self.entries.with_value(|all| all.iter().find(|entry| entry.slot.peek().as_ref() == Some(el)).copied())
    }

    // -------------------------------------------------------------- recherche

    pub fn search(self, text: String) {
        if self.query.get_untracked() == text {
            return;
        }
        let shown: HashSet<u32> = self
            .parts
            .with_value(|parts| parts.iter().filter(|(_, slot)| slot.peek().is_some()).map(|(id, _)| *id).collect());
        self.query.set(text);
        self.filter();
        self.sort();
        self.later(move || {
            self.put_back(&shown);
            self.select_first();
        });
    }

    /// Note chaque élément.
    fn filter(self) {
        let entries = self.entries.get_value();
        let counted = || entries.iter().filter(|entry| !entry.forced);
        if !untrack(move || self.is_filtering()) {
            return self.found.update(|found| found.count = counted().count());
        }
        let (query, custom) = (self.query.get_untracked(), self.options.with_value(|o| o.filter.clone()));
        let mut found = Found::default();
        for entry in counted() {
            let value = entry.value.get_untracked();
            let score = entry.keywords.with_value(|keywords| match &custom {
                _ if value.is_empty() => 0.0,
                Some(filter) => filter(&value, &query, keywords),
                None => score(&value, &query, keywords),
            });
            found.scores.insert(entry.id, score);
            if score > 0.0 {
                found.count += 1;
                found.groups.extend(entry.group);
            }
        }
        self.found.set(found);
    }

    /// Place les éléments les plus pertinents en tête de leur groupe.
    fn sort(self) {
        let Some(list) = self.content.peek().filter(|_| untrack(move || self.is_filtering())) else { return };
        let score = |el: &HtmlElement| {
            let id = self.entry_of(el).map(|entry| entry.id)?;
            self.found.with_untracked(|found| found.scores.get(&id).copied())
        };
        let mut items: Vec<_> = self.usable().into_iter().map(|el| (score(&el).unwrap_or(0.0), el)).collect();
        items.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        for (_, el) in items {
            let group = closest(&el, GROUP_ITEMS);
            let container = group.unwrap_or_else(|| list.clone().into());
            let child = if el.parent_element().as_ref() == Some(&container) {
                Some(el.into())
            } else {
                closest(&el, GROUP_CHILD)
            };
            if let Some(child) = child {
                let _ = container.append_child(&child);
            }
        }
    }

    /// Remet à leur place d'origine les parties qui viennent de réapparaître.
    fn put_back(self, shown: &HashSet<u32>) {
        let parts: Vec<(bool, HtmlElement)> = self.parts.with_value(|parts| {
            parts.iter().filter_map(|(id, slot)| Some((shown.contains(id), slot.peek()?))).collect()
        });
        for (i, (_, el)) in parts.iter().enumerate().filter(|(_, (before, _))| !before) {
            let Some(parent) = el.parent_node() else { continue };
            let next =
                parts[i + 1..].iter().find(|(before, next)| *before && next.parent_node().as_ref() == Some(&parent));
            let next: Option<&Node> = next.map(|(_, next)| next.as_ref());
            let _ = parent.insert_before(el, next);
        }
    }

    /// Met la recherche à jour après l'ajout ou le retrait d'éléments.
    fn refresh_soon(self) {
        if self.queued.try_update_value(|queued| std::mem::replace(queued, true)) != Some(false) {
            return;
        }
        self.later(move || {
            self.queued.set_value(false);
            self.filter();
            self.sort();
            if self.value.get_untracked().is_empty() {
                self.later(move || self.select_first());
            }
        });
    }

    // -------------------------------------------------------------- sélection

    fn select_first(self) {
        let first = self.usable().into_iter().next();
        self.select(first.and_then(|el| self.entry_of(&el)).map(|entry| entry.value.get_untracked()), true);
    }

    fn select(self, value: Option<String>, scroll: bool) {
        let value = value.unwrap_or_default();
        if value == self.value.get_untracked() {
            return;
        }
        // Le focus resté sur la palette elle-même revient au champ.
        let within = |el: &HtmlElement| el.has_attribute("cmdk-input") || el.has_attribute("cmdk-root");
        if active_element().is_some_and(|el| within(&el))
            && let Some(target) = self.input.peek().or_else(|| self.list.peek())
        {
            focus(&target, false);
        }
        self.value.set(value);
        if scroll {
            self.later(move || self.reveal_selected());
        }
    }

    fn reveal_selected(self) {
        let Some(el) = self.selected() else { return };
        let is_first = el.parent_element().and_then(|parent| parent.first_element_child()).as_ref() == Some(&*el);
        if is_first
            && let Some(heading) = closest(&el, GROUP).and_then(|group| group.query_selector(HEADING).ok().flatten())
        {
            reveal(&heading);
        }
        reveal(&el);
    }

    fn select_element(self, el: &HtmlElement) {
        self.select(self.entry_of(el).map(|entry| entry.value.get_untracked()), true);
    }

    fn step(self, by: isize) {
        let items = self.usable();
        let selected = self.selected();
        let at = items.iter().position(|el| Some(el) == selected.as_ref()).map_or(-1, usize::cast_signed);
        let (next, count) = (at + by, items.len().cast_signed());
        let next = match next {
            _ if !self.options.with_value(|o| o.looping) => next,
            ..0 => count - 1,
            _ if next == count => 0,
            _ => next,
        };
        if let Some(el) = usize::try_from(next).ok().and_then(|next| items.get(next)) {
            self.select_element(el);
        }
    }

    fn step_group(self, by: isize) {
        let mut group = self.selected().and_then(|el| closest(&el, GROUP));
        while let Some(current) = group {
            let mut near = Some(current);
            group = loop {
                near =
                    near.and_then(|el| if by > 0 { el.next_element_sibling() } else { el.previous_element_sibling() });
                match &near {
                    Some(el) if !el.matches(GROUP).unwrap_or(false) => {}
                    _ => break near,
                }
            };
            if let Some(el) = group.as_ref().and_then(|group| query_all(group, USABLE).into_iter().next()) {
                return self.select_element(&el);
            }
        }
        self.step(by);
    }

    fn select_edge(self, last: bool) {
        let items = self.usable();
        if let Some(el) = if last { items.last() } else { items.first() } {
            self.select_element(el);
        }
    }

    fn key_down(self, ev: &KeyboardEvent) {
        if ev.default_prevented() || ev.is_composing() || ev.key_code() == 229 {
            return;
        }
        let letters = ev.ctrl_key() && self.options.with_value(|o| o.letter_keys);
        let toward = |by: isize| match () {
            () if ev.meta_key() => self.select_edge(by > 0),
            () if ev.alt_key() => self.step_group(by),
            () => self.step(by),
        };
        match ev.key().as_str() {
            "ArrowDown" => toward(1),
            "ArrowUp" => toward(-1),
            "n" | "j" if letters => toward(1),
            "p" | "k" if letters => toward(-1),
            "Home" => self.select_edge(false),
            "End" => self.select_edge(true),
            "Enter" => {
                ev.prevent_default();
                let entry = self.selected().and_then(|el| self.entry_of(&el));
                if let Some(entry) = entry.filter(|entry| !entry.disabled.get_untracked()) {
                    entry.choose.run(());
                }
                return;
            }
            _ => return,
        }
        ev.prevent_default();
    }

    /// Inscrit une partie dans l'ordre d'écriture, jusqu'à sa suppression.
    fn join(self, id: u32, slot: Slot) {
        self.parts.update_value(|parts| parts.push((id, slot)));
        on_cleanup(move || {
            self.parts.try_update_value(|parts| parts.retain(|(other, _)| *other != id));
        });
    }

    // -------------------------------------------------------------- éléments rendus

    pub fn as_root(self, render: As) -> As {
        render
            .with(self.root.capture())
            .attrs([("tabindex", fixed("-1")), ("cmdk-root", fixed(""))])
            .on(ev::keydown, move |ev: KeyboardEvent| self.key_down(&ev))
    }

    /// Nom de la palette, lu par les lecteurs d'écran.
    pub fn label(self, label: MaybeProp<String>) -> AnyView {
        const HIDDEN: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0, 0, 0, 0);white-space:nowrap;border-width:0";
        As::label()
            .attrs([("cmdk-label", fixed("")), ("for", self.input_id), ("id", self.label_id), ("style", fixed(HIDDEN))])
            .view(Some(Box::new(move || (move || label.get()).into_any())))
    }

    /// Attributs du champ de recherche.
    pub fn input_attrs(self) -> Vec<(&'static str, Text)> {
        vec![
            ("cmdk-input", fixed("")),
            ("autocomplete", fixed("off")),
            ("autocorrect", fixed("off")),
            ("aria-autocomplete", fixed("list")),
            ("role", fixed("combobox")),
            ("aria-expanded", fixed("true")),
            ("aria-controls", self.list_id),
            ("aria-labelledby", self.label_id),
            ("aria-activedescendant", self.active_id.into()),
            ("id", self.input_id),
            ("type", fixed("text")),
        ]
    }

    pub fn input_slot(self) -> Slot {
        self.input
    }

    pub fn list(self, render: As, label: MaybeProp<String>, children: Option<Children>) -> AnyView {
        self.follow_height();
        let content = self.content;
        render
            .with(self.list.capture())
            .attrs([
                ("cmdk-list", fixed("")),
                ("role", fixed("listbox")),
                ("tabindex", fixed("-1")),
                ("aria-activedescendant", self.active_id.into()),
                ("aria-label", Signal::derive(move || Some(label.get().unwrap_or_else(|| "Suggestions".to_string())))),
                ("id", self.list_id),
            ])
            .view(Some(Box::new(move || {
                As::div().attrs([("cmdk-list-sizer", fixed(""))]).with(content.capture()).view(children)
            })))
    }

    /// Publie la hauteur du contenu dans `--cmdk-list-height`, pour animer la liste.
    fn follow_height(self) {
        let frame = Frame::new();
        Effect::new(move |_| {
            let (Some(list), Some(content)) = (self.list.get(), self.content.get()) else { return };
            let measured = content.clone();
            let callback = Closure::<dyn FnMut(JsValue)>::new(move |_| {
                let (list, content) = (list.clone(), measured.clone());
                frame.request(move || {
                    set_style(
                        &list,
                        "--cmdk-list-height",
                        Some(&format!("{:.1}px", f64::from(content.offset_height()))),
                    );
                });
            });
            if let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                observer.observe(&content);
                cleanup(move || observer.disconnect());
            }
            hold(callback);
        });
    }

    pub fn item(self, options: ItemOptions, render: impl Fn() -> As + Send + 'static, children: ChildrenFn) -> AnyView {
        let ItemOptions { value, keywords, disabled, forced, on_select } = options;
        let (id, group, slot) = (next_id(), use_context::<InGroup>(), Slot::new());
        let forced = forced || group.is_some_and(|group| group.forced);
        let own = RwSignal::new(String::new());
        let choose = Callback::new(move |()| {
            self.select(Some(own.get_untracked()), false);
            if let Some(on_select) = on_select {
                on_select.run(own.get_untracked());
            }
        });
        let entry = Entry {
            id,
            group: group.map(|group| group.id),
            value: own,
            keywords: StoredValue::new(keywords.0.iter().map(|word| word.trim().to_string()).collect()),
            slot,
            disabled,
            forced,
            choose,
        };
        self.join(id, slot);
        self.entries.update_value(|entries| entries.push(entry));
        on_cleanup(move || {
            if self.entries.is_disposed() {
                return;
            }
            let was_selected = slot.peek().is_some_and(|el| self.selected() == Some(el));
            self.entries.update_value(|entries| entries.retain(|entry| entry.id != id));
            self.refresh_soon();
            if was_selected {
                self.later(move || self.select_first());
            }
        });
        Effect::new(move |_| {
            let el = slot.get();
            let text = value.get().or_else(|| el?.text_content());
            if let Some(text) = text.map(|text| text.trim().to_string())
                && own.get_untracked() != text
            {
                own.set(text);
                self.refresh_soon();
            }
        });
        let shown = Memo::new(move |_| {
            forced || !self.is_filtering() || self.found.with(|f| f.scores.get(&id).is_some_and(|score| *score > 0.0))
        });
        let chosen = move || own.with(|own| !own.is_empty() && *own == self.value.get());
        let id = auto_id(MaybeProp::default());
        (move || {
            shown.get().then(|| {
                render()
                    .with(slot.capture())
                    .replace_attrs([("id", id)])
                    .attrs([
                        ("cmdk-item", fixed("")),
                        ("role", fixed("option")),
                        ("aria-disabled", truth(move || disabled.get())),
                        ("aria-selected", truth(chosen)),
                        ("data-disabled", truth(move || disabled.get())),
                        ("data-selected", truth(chosen)),
                        ("data-value", Signal::derive(move || Some(own.get()).filter(|own| !own.is_empty()))),
                    ])
                    .on(ev::pointermove, move |_: PointerEvent| {
                        if !disabled.get_untracked() && self.options.with_value(|o| o.hover_selects) {
                            self.select(Some(own.get_untracked()), false);
                        }
                    })
                    .on(ev::click, move |_: MouseEvent| {
                        if !disabled.get_untracked() {
                            choose.run(());
                        }
                    })
                    .view(Some(Box::new({
                        let children = children.clone();
                        move || children()
                    })))
            })
        })
        .into_any()
    }

    pub fn group(
        self,
        render: As,
        heading: MaybeProp<String>,
        value: MaybeProp<String>,
        forced: bool,
        children: Option<Children>,
    ) -> AnyView {
        let (id, slot) = (next_id(), Slot::new());
        self.join(id, slot);
        let shown = move || forced || !self.is_filtering() || self.found.with(|found| found.groups.contains(&id));
        let heading_id = auto_id(MaybeProp::default());
        let name = move || value.get().or_else(|| heading.get()).map(|name| name.trim().to_string());
        let mounted = Signal::derive(move || slot.get().is_some());
        render
            .with(slot.capture())
            .attrs([
                ("cmdk-group", fixed("")),
                ("role", fixed("presentation")),
                ("hidden", mark(move || !shown())),
                ("data-value", Signal::derive(move || name().filter(|_| mounted.get()))),
            ])
            .view(Some(Box::new(move || {
                let title = move || {
                    heading.get().map(|heading| {
                        As::div()
                            .attrs([
                                ("cmdk-group-heading", fixed("")),
                                ("aria-hidden", fixed("true")),
                                ("id", heading_id),
                            ])
                            .view(Some(Box::new(move || heading.into_any())))
                    })
                };
                let labelled = Signal::derive(move || heading_id.get().filter(|_| heading.get().is_some()));
                let items = As::div().attrs([
                    ("cmdk-group-items", fixed("")),
                    ("role", fixed("group")),
                    ("aria-labelledby", labelled),
                ]);
                let children = move || {
                    provide_context(InGroup { id, forced });
                    children.map_or_else(|| ().into_any(), |children| children())
                };
                view! { {title} {items.view(Some(Box::new(children)))} }.into_any()
            })))
    }

    /// Séparateur, masqué pendant une recherche sauf s'il est `forced`.
    pub fn separator(self, render: impl Fn() -> As + Send + 'static, forced: bool) -> AnyView {
        let slot = Slot::new();
        self.join(next_id(), slot);
        let idle = Memo::new(move |_| self.query.with(String::is_empty));
        (move || {
            (forced || idle.get()).then(|| {
                render()
                    .with(slot.capture())
                    .attrs([("cmdk-separator", fixed("")), ("role", fixed("separator"))])
                    .view(None)
            })
        })
        .into_any()
    }

    /// Message affiché sans résultat.
    pub fn empty(self, render: impl Fn() -> As + Send + 'static, children: ChildrenFn) -> AnyView {
        let none = Memo::new(move |_| self.found.with(|found| found.count == 0));
        (move || {
            none.get().then(|| {
                let children = children.clone();
                render()
                    .attrs([("cmdk-empty", fixed("")), ("role", fixed("presentation"))])
                    .view(Some(Box::new(move || children())))
            })
        })
        .into_any()
    }
}

pub(crate) struct ItemOptions {
    pub value: MaybeProp<String>,
    pub keywords: Values,
    pub disabled: Signal<bool>,
    pub forced: bool,
    pub on_select: Option<Callback<String>>,
}
