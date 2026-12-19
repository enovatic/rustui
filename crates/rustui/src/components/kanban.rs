//! Tableau à colonnes : on range les cartes d'une colonne à l'autre, et les colonnes entre elles.

use crate::drag::{
    DragArea, DragCollision, DragEvent, DragModifier, DragRect, DragSetup, DragShift, DragTexts, OverlayLook, SortItem,
    SortList, SortStrategy, TouchHold, array_move,
};
use crate::{As, cn};
use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::context::Provider;
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

/// Colonnes dans l'ordre d'affichage : leur identifiant et leurs cartes.
pub type KanbanColumns<T> = Vec<(String, Vec<T>)>;

/// Ce qui est tenu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KanbanKind {
    #[default]
    Item,
    Column,
}

/// Élément tenu, reçu par le contenu de [`KanbanOverlay`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanHeld {
    pub value: String,
    pub kind: KanbanKind,
}

/// Carte posée, reçue par `on_move`.
#[derive(Clone, Debug, PartialEq)]
pub struct KanbanMove {
    pub event: DragEvent,
    pub active_container: String,
    pub active_index: usize,
    pub over_container: String,
    pub over_index: usize,
}

/// Nouvel ordre, reçu par `on_value_commit` une fois le geste fini.
#[derive(Clone, Debug, PartialEq)]
pub struct KanbanCommit<T> {
    pub value: KanbanColumns<T>,
    pub kind: KanbanKind,
    pub event: DragEvent,
    pub active_container: String,
    pub active_index: usize,
    pub over_container: String,
    pub over_index: usize,
    /// Ordre avant le geste.
    pub previous_value: KanbanColumns<T>,
}

/// Identifiants des colonnes, chacune avec ceux de ses cartes.
type Order = Vec<(String, Vec<String>)>;

fn is_column(order: &Order, id: &str) -> bool {
    order.iter().any(|(column, _)| column == id)
}

/// Colonne qui porte cet identifiant, ou qui contient cette carte.
fn column_of(order: &Order, id: &str) -> Option<usize> {
    let column = order.iter().position(|(column, _)| column == id);
    column.or_else(|| order.iter().position(|(_, items)| items.iter().any(|item| item == id)))
}

fn place_in(order: &Order, column: usize, id: &str) -> Option<usize> {
    order[column].1.iter().position(|item| item == id)
}

#[derive(Clone, Copy)]
struct KanbanContext {
    area: DragArea,
    order: Memo<Order>,
}

impl KanbanContext {
    /// Ce qui est tenu en ce moment.
    fn held(self) -> Option<KanbanKind> {
        self.area.active.with(|active| active.as_deref().map(|id| self.kind(id)))
    }

    fn kind(self, id: &str) -> KanbanKind {
        if self.order.with(|order| is_column(order, id)) { KanbanKind::Column } else { KanbanKind::Item }
    }
}

/// Liste à laquelle appartiennent les éléments placés dedans.
#[derive(Clone, Copy)]
struct Siblings(SortList);

/// Colonne ou carte qui contient une poignée. Sans `SortItem`, c'est la copie qui suit le pointeur.
#[derive(Clone, Copy)]
struct Owned {
    item: Option<SortItem>,
    disabled: MaybeProp<bool>,
    held: Signal<bool>,
}

impl Owned {
    fn new(context: KanbanContext, item: Option<SortItem>, disabled: MaybeProp<bool>, kind: KanbanKind) -> Self {
        match item {
            // Toutes les poignées d'un même genre montrent qu'un geste est en cours.
            Some(_) => Self { item, disabled, held: Memo::new(move |_| context.held() == Some(kind)).into() },
            None => Self { item, disabled: Some(false).into(), held: Signal::stored(true) },
        }
    }

    fn locked(self) -> Signal<bool> {
        Signal::derive(move || self.disabled.get().unwrap_or(false))
    }
}

#[derive(Clone, Copy)]
struct ColumnContext(Owned);

#[derive(Clone, Copy)]
struct ItemContext(Owned);

/// Présent dans la copie qui suit le pointeur.
#[derive(Clone, Copy)]
struct InCopy;

/// Règle de visée : la colonne la plus proche pour une colonne, la carte sous le pointeur pour une carte.
fn aim(
    order: &Order,
    last: StoredValue<Option<String>>,
    active: &str,
    held: DragRect,
    pointer: Option<DragShift>,
    places: &[(String, DragRect)],
) -> Option<String> {
    let first = |rule: DragCollision, places: &[(String, DragRect)]| {
        rule.rank(held, pointer, places).first().map(ToString::to_string)
    };
    let only = |keep: &dyn Fn(&str) -> bool| -> Vec<_> { places.iter().filter(|(id, _)| keep(id)).cloned().collect() };
    if is_column(order, active) {
        return first(DragCollision::ClosestCenter, &only(&|id| is_column(order, id)));
    }
    if pointer.is_none() {
        return first(DragCollision::Overlap, places);
    }
    let Some(mut over) = first(DragCollision::UnderPointer, places) else {
        // Entre deux cibles, la dernière reste : l'aperçu ne bouge pas.
        return last.get_value().or_else(|| first(DragCollision::Overlap, places));
    };
    // Dans le vide d'une colonne, sa carte la plus proche.
    if let Some((_, items)) = order.iter().find(|(column, _)| *column == over) {
        let cards = only(&|id| items.iter().any(|item| item == id));
        over = first(DragCollision::ClosestCenter, &cards).unwrap_or(over);
    }
    last.set_value(Some(over.clone()));
    Some(over)
}

/// Tableau à colonnes. Il annonce le nouvel ordre ; c'est l'appelant qui le garde et l'affiche.
///
/// Les cartes changent de place pendant le geste : `on_value_change` est appelé à chaque étape, `on_value_commit`
/// une seule fois à la fin. À utiliser avec [`KanbanOverlay`], qui dessine la copie qui suit le pointeur.
#[component]
pub fn Kanban<T, F>(
    #[prop(into)] value: Signal<KanbanColumns<T>>,
    #[prop(into)] on_value_change: Callback<KanbanColumns<T>>,
    /// Identifiant d'une carte, unique dans tout le tableau, colonnes comprises.
    get_item_value: F,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    /// Remplace le déplacement des cartes : elles ne bougent qu'une fois posées, et c'est l'appelant qui les range.
    #[prop(into, optional)]
    on_move: Option<Callback<KanbanMove>>,
    /// Appelé une fois le geste fini, avec l'ordre précédent, par exemple pour l'enregistrer.
    #[prop(into, optional)]
    on_value_commit: Option<Callback<KanbanCommit<T>>>,
    /// Remet les cartes à leur place quand le geste est abandonné.
    #[prop(optional)]
    restore_on_cancel: bool,
    #[prop(into, optional)] on_drag_start: Option<Callback<String>>,
    #[prop(into, optional)] on_drag_end: Option<Callback<DragEvent>>,
    #[prop(into, optional)] on_drag_cancel: Option<Callback<DragEvent>>,
    /// Limites du déplacement.
    #[prop(optional)]
    modifiers: Vec<DragModifier>,
    /// Annonces destinées aux lecteurs d'écran.
    #[prop(optional)]
    texts: DragTexts,
    children: Children,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    F: Fn(&T) -> String + Send + Sync + 'static,
{
    let id_of = StoredValue::new(get_item_value);
    let order_of = move |columns: &KanbanColumns<T>| -> Order {
        id_of.with_value(|id_of| {
            columns.iter().map(|(column, items)| (column.clone(), items.iter().map(id_of).collect())).collect()
        })
    };
    let order = Memo::new(move |_| value.with(order_of));
    #[cfg(debug_assertions)]
    Effect::new(move |_| {
        order.with(|order| {
            let ids: Vec<_> = order.iter().flat_map(|(_, items)| items).collect();
            if let Some((_, id)) = ids.iter().enumerate().find(|(at, id)| ids[..*at].contains(id)) {
                leptos::logging::warn!(
                    "[Kanban] Duplicate item id \"{id}\". Item ids must be unique across all columns, or drag and drop will misbehave."
                );
            }
        });
    });
    let last_over = StoredValue::new(None::<String>);
    // Ordre, colonne et place avant le geste.
    let origin = StoredValue::new(None::<(KanbanColumns<T>, Option<String>, usize)>);

    let commit = move |next: KanbanColumns<T>, event: DragEvent, kind: KanbanKind| {
        let Some((previous_value, container, index)) = origin.get_value() else { return };
        let Some(on_value_commit) = on_value_commit else { return };
        let id = event.active.clone();
        let (active_container, over_container, over_index) = match kind {
            KanbanKind::Column => {
                let Some(at) = next.iter().position(|(column, _)| *column == id).filter(|at| *at != index) else {
                    return;
                };
                (id.clone(), event.over.clone().unwrap_or(id), at)
            }
            KanbanKind::Item => {
                let order = order_of(&next);
                let found =
                    order.iter().enumerate().find_map(|(at, (column, _))| Some((column, place_in(&order, at, &id)?)));
                let Some((column, at)) =
                    found.filter(|(column, at)| container.as_ref() != Some(column) || *at != index)
                else {
                    return;
                };
                (container.unwrap_or_else(|| column.clone()), column.clone(), at)
            }
        };
        on_value_commit.run(KanbanCommit {
            value: next,
            kind,
            event,
            active_container,
            active_index: index,
            over_container,
            over_index,
            previous_value,
        });
    };
    let start = move |id: String| {
        last_over.set_value(None);
        if let Some(on_drag_start) = on_drag_start {
            on_drag_start.run(id.clone());
        }
        if on_value_commit.is_none() && !restore_on_cancel {
            return;
        }
        let (container, index) = order.with_untracked(|order| {
            if let Some(at) = order.iter().position(|(column, _)| *column == id) {
                return (Some(id.clone()), at);
            }
            match column_of(order, &id).and_then(|column| Some((column, place_in(order, column, &id)?))) {
                Some((column, at)) => (Some(order[column].0.clone()), at),
                None => (None, usize::MAX),
            }
        });
        origin.set_value(Some((value.get_untracked(), container, index)));
    };
    let pass_over = move |event: DragEvent| {
        let Some(over) = event.over.filter(|_| on_move.is_none()) else { return };
        let order = order.get_untracked();
        if is_column(&order, &event.active) {
            return;
        }
        let Some((from, to)) = column_of(&order, &event.active).zip(column_of(&order, &over)) else { return };
        let Some(active) = place_in(&order, from, &event.active) else { return };
        let mut columns = value.get_untracked();
        if from == to {
            // Au-dessus de la colonne elle-même, la carte en prend la fin.
            let at = place_in(&order, to, &over).unwrap_or(order[to].1.len() - 1);
            if at == active {
                return;
            }
            columns[from].1 = array_move(&columns[from].1, active, at);
        } else {
            let at = place_in(&order, to, &over).unwrap_or(order[to].1.len());
            let moved = columns[from].1.remove(active);
            columns[to].1.insert(at, moved);
        }
        on_value_change.run(columns);
    };
    let cancel = move |event: DragEvent| {
        if on_move.is_none()
            && let Some((previous, ..)) = origin.get_value()
        {
            if restore_on_cancel {
                on_value_change.run(previous);
            } else {
                // Les cartes restent où l'aperçu les a mises.
                commit(value.get_untracked(), event.clone(), KanbanKind::Item);
            }
        }
        origin.set_value(None);
        last_over.set_value(None);
        if let Some(on_drag_cancel) = on_drag_cancel {
            on_drag_cancel.run(event);
        }
    };
    let drop_at = move |event: DragEvent| {
        last_over.set_value(None);
        // L'ordre affiché au moment du geste, même si `on_drag_end` le change.
        let (columns, order) = (value.get_untracked(), order.get_untracked());
        if let Some(on_drag_end) = on_drag_end {
            on_drag_end.run(event.clone());
        }
        let settle = || {
            let Some(over) = event.over.clone() else {
                return commit(value.get_untracked(), event.clone(), KanbanKind::Item);
            };
            if is_column(&order, &event.active) {
                let place = |id: &str| order.iter().position(|(column, _)| column == id);
                let Some((from, to)) = place(&event.active).zip(place(&over)).filter(|(from, to)| from != to) else {
                    return;
                };
                let next = array_move(&columns, from, to);
                on_value_change.run(next.clone());
                return commit(next, event.clone(), KanbanKind::Column);
            }
            let ends = column_of(&order, &event.active).zip(column_of(&order, &over));
            if let Some(on_move) = on_move {
                let Some((from, to)) = ends else { return };
                let Some(active_index) = place_in(&order, from, &event.active) else { return };
                return on_move.run(KanbanMove {
                    event: event.clone(),
                    active_container: order[from].0.clone(),
                    active_index,
                    over_container: order[to].0.clone(),
                    over_index: place_in(&order, to, &over).unwrap_or(order[to].1.len()),
                });
            }
            let mut next = columns;
            if let Some((from, to)) = ends.filter(|(from, to)| from == to)
                && let Some(active) = place_in(&order, from, &event.active)
            {
                let at = place_in(&order, to, &over).unwrap_or(order[to].1.len() - 1);
                if at != active {
                    next[from].1 = array_move(&next[from].1, active, at);
                    on_value_change.run(next.clone());
                }
            }
            commit(next, event.clone(), KanbanKind::Item);
        };
        settle();
        origin.set_value(None);
    };
    let area = DragArea::new(DragSetup {
        aim: Some(Arc::new(move |active, held, pointer, places| {
            order.with_untracked(|order| aim(order, last_over, active, held, pointer, places))
        })),
        modifiers,
        mouse_distance: 10.0,
        touch_hold: Some(TouchHold { delay: Duration::from_millis(250), tolerance: 5.0 }),
        texts,
        on_start: Some(Callback::new(start)),
        on_over: Some(Callback::new(pass_over)),
        on_end: Some(Callback::new(drop_at)),
        on_cancel: Some(Callback::new(cancel)),
        ..Default::default()
    });
    let context = KanbanContext { area, order };
    let held = Memo::new(move |_| area.active.with(Option::is_some));
    let root = render
        .unwrap_or_else(As::div)
        .slot("kanban")
        .attrs([("data-dragging", Signal::derive(move || Some(held.get().to_string())))])
        .class(Signal::derive(move || {
            cn!(if held.get() { "cursor-grabbing!" } else { "" }, class.get().unwrap_or_default())
        }))
        .around(move |children| view! { <Provider value=context>{children()}</Provider> }.into_any())
        .view(Some(children));
    view! {
        {root}
        {area.voice()}
    }
}

/// Rangée des colonnes, à placer dans [`Kanban`].
#[component]
pub fn KanbanBoard(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<KanbanContext>();
    let columns =
        Memo::new(move |_| context.order.with(|order| order.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>()));
    let list = SortList::new(context.area, columns.into(), SortStrategy::Grid);
    render
        .unwrap_or_else(As::div)
        .slot("kanban-board")
        .class(Signal::derive(move || cn!("grid auto-rows-fr gap-4 sm:grid-cols-3", class.get().unwrap_or_default())))
        .around(move |children| view! { <Provider value=Siblings(list)>{children()}</Provider> }.into_any())
        .view(Some(children))
}

/// Élément qu'on peut ranger : `around` donne à son contenu de quoi trouver sa poignée.
fn sortable(
    root: As,
    value: String,
    class: Signal<String>,
    item: Option<SortItem>,
    disabled: MaybeProp<bool>,
    around: impl FnOnce(Children) -> AnyView + Send + 'static,
) -> As {
    let held = Memo::new(move |_| item.is_none_or(|item| item.is_dragging()));
    if let Some(item) = item {
        item.follow();
    }
    let attribute = move || disabled.get().filter(|_| item.is_some()).map(|disabled| disabled.to_string());
    let root = root
        .attrs([
            ("data-value", Signal::derive(move || Some(value.clone()))),
            ("data-dragging", Signal::derive(move || Some(held.get().to_string()))),
            ("data-disabled", Signal::derive(attribute)),
        ])
        .class(class)
        .around(around);
    match item {
        Some(item) => root.with(item.slot.capture()),
        None => root,
    }
}

/// Élément de la liste qui l'entoure, sauf dans la copie qui suit le pointeur.
fn own_item(value: &str) -> Option<SortItem> {
    if use_context::<InCopy>().is_some() {
        return None;
    }
    Some(expect_context::<Siblings>().0.item(value.to_string()))
}

fn faded(item: Option<SortItem>, disabled: MaybeProp<bool>) -> String {
    let Some(item) = item else { return String::new() };
    cn!(
        if item.is_dragging() { "opacity-50 z-50" } else { "" },
        if disabled.get().unwrap_or(false) { "opacity-50" } else { "" }
    )
}

/// Colonne, à placer dans [`KanbanBoard`]. Elle se range par sa [`KanbanColumnHandle`].
#[component]
pub fn KanbanColumn(
    /// Identifiant de la colonne dans la valeur de [`Kanban`].
    #[prop(into)]
    value: String,
    /// Empêche de prendre la colonne. Les autres peuvent encore passer devant elle.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    children: Children,
) -> impl IntoView {
    let item = own_item(&value);
    let owned = Owned::new(expect_context(), item, disabled, KanbanKind::Column);
    let class = Signal::derive(move || {
        cn!("group/kanban-column flex flex-col", faded(item, disabled), class.get().unwrap_or_default())
    });
    let root = render.unwrap_or_else(As::div).slot("kanban-column");
    sortable(root, value, class, item, disabled, move |children| {
        view! { <Provider value=ColumnContext(owned)>{children()}</Provider> }.into_any()
    })
    .view(Some(children))
}

/// Poignée d'une [`KanbanColumn`], visible au survol de la colonne ou au focus clavier.
#[component]
pub fn KanbanColumnHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Montre une main au survol.
    #[prop(default = true)]
    cursor: bool,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ColumnContext(owned) = expect_context();
    let base = "opacity-0 transition-opacity group-hover/kanban-column:opacity-100 focus-visible:opacity-100 has-focus-visible:opacity-100";
    let root = handle(render, "kanban-column-handle", owned, cursor, base, class);
    match owned.item {
        Some(item) => root.with(item.describe(owned.locked()).into_any_attr()),
        None => root,
    }
    .view(children)
}

fn handle(
    render: Option<As>,
    slot: &'static str,
    owned: Owned,
    cursor: bool,
    base: &'static str,
    class: MaybeProp<String>,
) -> As {
    let hand = move || match (cursor, owned.held.get()) {
        (false, _) => "",
        (true, true) => "cursor-grabbing!",
        (true, false) => "cursor-grab!",
    };
    let root = render
        .unwrap_or_else(As::div)
        .slot(slot)
        .attrs([
            ("data-dragging", Signal::derive(move || Some(owned.held.get().to_string()))),
            ("data-disabled", Signal::derive(move || owned.disabled.get().map(|disabled| disabled.to_string()))),
        ])
        .class(Signal::derive(move || cn!(base, hand(), class.get().unwrap_or_default())));
    match owned.item {
        Some(item) => root.with(item.handle(owned.locked()).into_any_attr()),
        None => root,
    }
}

/// Liste des cartes d'une [`KanbanColumn`].
#[component]
pub fn KanbanColumnContent(
    /// Identifiant de la colonne dans la valeur de [`Kanban`].
    #[prop(into)]
    value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<KanbanContext>();
    let items = Memo::new(move |_| {
        context.order.with(|order| {
            let column = order.iter().find(|(column, _)| *column == value);
            column.map(|(_, items)| items.clone()).unwrap_or_default()
        })
    });
    let list = SortList::new(context.area, items.into(), SortStrategy::Vertical);
    render
        .unwrap_or_else(As::div)
        .slot("kanban-column-content")
        .class(Signal::derive(move || cn!("flex flex-col gap-2", class.get().unwrap_or_default())))
        .around(move |children| view! { <Provider value=Siblings(list)>{children()}</Provider> }.into_any())
        .view(Some(children))
}

/// Carte, à placer dans [`KanbanColumnContent`]. Elle se prend par sa [`KanbanItemHandle`].
#[component]
pub fn KanbanItem(
    /// Identifiant rendu par `get_item_value` pour cette carte.
    #[prop(into)]
    value: String,
    /// Empêche de prendre la carte. Les autres peuvent encore passer devant elle.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    children: Children,
) -> impl IntoView {
    let item = own_item(&value);
    let owned = Owned::new(expect_context(), item, disabled, KanbanKind::Item);
    let class = Signal::derive(move || cn!(faded(item, disabled), class.get().unwrap_or_default()));
    let root = render.unwrap_or_else(As::div).slot("kanban-item");
    let root = sortable(root, value, class, item, disabled, move |children| {
        view! { <Provider value=ItemContext(owned)>{children()}</Provider> }.into_any()
    });
    match item {
        Some(item) => root.with(item.describe(owned.locked()).into_any_attr()),
        None => root,
    }
    .view(Some(children))
}

/// Poignée d'une [`KanbanItem`]. Elle peut entourer toute la carte.
#[component]
pub fn KanbanItemHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Montre une main au survol.
    #[prop(default = true)]
    cursor: bool,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ItemContext(owned) = expect_context();
    handle(render, "kanban-item-handle", owned, cursor, "", class).view(children)
}

/// Copie qui suit le pointeur, à placer dans [`Kanban`], après [`KanbanBoard`].
///
/// Sans `content`, c'est un cadre vide aux dimensions de l'élément tenu, à habiller avec `class`.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::{KanbanHeld, KanbanOverlay};
/// # fn demo() -> impl IntoView {
/// view! { <KanbanOverlay content=move |held: KanbanHeld| view! { <p>{held.value}</p> }.into_any() /> }
/// # }
/// ```
#[component]
pub fn KanbanOverlay(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Dessine l'élément tenu. Les colonnes et les cartes placées dedans deviennent de simples copies.
    #[prop(into, optional)]
    content: Option<Callback<KanbanHeld, AnyView>>,
) -> impl IntoView {
    let context = expect_context::<KanbanContext>();
    let class = Signal::derive(move || Some(cn!("z-50 cursor-grabbing", class.get().unwrap_or_default())));
    context.area.overlay(OverlayLook { class: class.into(), landing: Some("0.4") }, move |value| {
        let held = KanbanHeld { kind: untrack(|| context.kind(&value)), value };
        let content = move || content.map(|content| content.run(held));
        view! { <Provider value=InCopy>{content()}</Provider> }.into_any()
    });
}
