//! Liste ou grille dont on change l'ordre à la souris, au doigt ou au clavier.

use crate::drag::{
    DragArea, DragCollision, DragEvent, DragModifier, DragSetup, DragTexts, OverlayLook, SortItem, SortList,
    SortStrategy, TouchHold, array_move,
};
use crate::{As, cn};
use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::context::Provider;
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

/// Façon dont les éléments s'écartent pour celui qu'on tient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortableStrategy {
    /// Une colonne.
    #[default]
    Vertical,
    /// Une rangée, dont les éléments peuvent avoir des largeurs différentes.
    Horizontal,
    /// Plusieurs rangées.
    Grid,
}

impl From<SortableStrategy> for SortStrategy {
    fn from(strategy: SortableStrategy) -> Self {
        match strategy {
            SortableStrategy::Vertical => Self::Vertical,
            SortableStrategy::Horizontal | SortableStrategy::Grid => Self::Grid,
        }
    }
}

/// Déplacement demandé, reçu par `on_move`.
#[derive(Clone, Debug, PartialEq)]
pub struct SortableMove {
    pub event: DragEvent,
    /// Place de l'élément tenu.
    pub active_index: usize,
    /// Place où il est posé.
    pub over_index: usize,
}

/// Nouvel ordre, reçu par `on_value_commit` après `on_value_change`.
#[derive(Clone, Debug, PartialEq)]
pub struct SortableCommit<T> {
    pub value: Vec<T>,
    pub previous_value: Vec<T>,
    pub event: DragEvent,
    pub active_index: usize,
    pub over_index: usize,
}

type DrawItem = Arc<dyn Fn() -> AnyView + Send + Sync>;

#[derive(Clone, Copy)]
struct SortableContext {
    list: SortList,
    /// De quoi redessiner chaque élément dans la copie qui suit le pointeur.
    copies: StoredValue<Vec<(String, DrawItem)>>,
}

/// Élément qui contient une poignée. Sans `SortItem`, c'est la copie qui suit le pointeur.
#[derive(Clone, Copy)]
struct ItemContext {
    item: Option<SortItem>,
    /// Absent tant que l'élément ne dit rien : l'attribut `data-disabled` l'est alors aussi.
    disabled: MaybeProp<bool>,
}

/// Présent dans la copie qui suit le pointeur.
#[derive(Clone, Copy)]
struct InCopy;

/// Liste triable. Elle annonce le nouvel ordre ; c'est l'appelant qui le garde et l'affiche.
///
/// Chaque élément est un [`SortableItem`], pris par sa [`SortableItemHandle`].
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::{Sortable, SortableItem, SortableItemHandle};
/// # fn demo() -> impl IntoView {
/// let names = RwSignal::new(vec!["Ada".to_string(), "Grace".to_string()]);
/// view! {
///     <Sortable value=names on_value_change=move |next| names.set(next) get_item_value=|name: &String| name.clone()>
///         <For each=move || names.get() key=|name| name.clone() let:name>
///             <SortableItem value=name.clone()>
///                 <SortableItemHandle>"⠿"</SortableItemHandle>
///                 {name.clone()}
///             </SortableItem>
///         </For>
///     </Sortable>
/// }
/// # }
/// ```
#[component]
pub fn Sortable<T, F>(
    #[prop(into)] value: Signal<Vec<T>>,
    #[prop(into)] on_value_change: Callback<Vec<T>>,
    /// Identifiant d'un élément, unique dans la liste.
    get_item_value: F,
    #[prop(optional)] strategy: SortableStrategy,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    /// Remplace le changement d'ordre : `on_value_change` et `on_value_commit` ne sont alors pas appelés.
    #[prop(into, optional)]
    on_move: Option<Callback<SortableMove>>,
    /// Appelé après `on_value_change`, avec l'ordre précédent, par exemple pour l'enregistrer.
    #[prop(into, optional)]
    on_value_commit: Option<Callback<SortableCommit<T>>>,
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
    let ids = Memo::new(move |_| value.with(|items| items.iter().map(&get_item_value).collect::<Vec<_>>()));
    #[cfg(debug_assertions)]
    Effect::new(move |_| {
        ids.with(|ids| {
            if let Some((_, id)) = ids.iter().enumerate().find(|(at, id)| ids[..*at].contains(id)) {
                leptos::logging::warn!(
                    "[Sortable] Duplicate item id \"{id}\". Item ids must be unique, or drag and drop will misbehave."
                );
            }
        });
    });
    let drop_at = move |event: DragEvent| {
        if let Some(on_drag_end) = on_drag_end {
            on_drag_end.run(event.clone());
        }
        let place = |id: &String| ids.with_untracked(|ids| ids.iter().position(|item| item == id));
        let Some((from, to)) = place(&event.active).zip(event.over.as_ref().and_then(place)) else { return };
        if from == to {
            return;
        }
        if let Some(on_move) = on_move {
            return on_move.run(SortableMove { event, active_index: from, over_index: to });
        }
        let previous_value = value.get_untracked();
        let next = array_move(&previous_value, from, to);
        on_value_change.run(next.clone());
        if let Some(on_value_commit) = on_value_commit {
            on_value_commit.run(SortableCommit {
                value: next,
                previous_value,
                event,
                active_index: from,
                over_index: to,
            });
        }
    };
    let area = DragArea::new(DragSetup {
        collision: DragCollision::Overlap,
        modifiers,
        mouse_distance: 10.0,
        touch_hold: Some(TouchHold { delay: Duration::from_millis(250), tolerance: 5.0 }),
        texts,
        on_start: on_drag_start,
        on_end: Some(Callback::new(drop_at)),
        on_cancel: on_drag_cancel,
        ..Default::default()
    });
    let context = SortableContext {
        list: SortList::new(area, ids.into(), strategy.into()),
        copies: StoredValue::new(Vec::new()),
    };
    let look = OverlayLook { class: "z-50 cursor-grabbing".into(), landing: Some("0.4") };
    area.overlay(look, move |active| {
        let copy =
            context.copies.with_value(|all| all.iter().find(|(id, _)| *id == active).map(|(_, copy)| copy.clone()));
        view! {
            <Provider value=context>
                <Provider value=InCopy>{copy.map(|copy| copy())}</Provider>
            </Provider>
        }
        .into_any()
    });
    let held = Memo::new(move |_| area.active.with(Option::is_some));
    let root = render
        .unwrap_or_else(As::div)
        .slot("sortable")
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

/// Élément d'un [`Sortable`].
///
/// Son contenu est dessiné une seconde fois dans la copie qui suit le pointeur.
#[component]
pub fn SortableItem(
    /// Identifiant rendu par `get_item_value` pour cet élément.
    #[prop(into)]
    value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Empêche de prendre l'élément. Les autres peuvent encore passer devant lui.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    /// Élément HTML à rendre, par exemple `render=As::li`.
    #[prop(default = As::div)]
    render: fn() -> As,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<SortableContext>();
    let id = value.clone();
    let root = move |held: Signal<bool>, class: Signal<String>, item: ItemContext, children: ChildrenFn| {
        let id = id.clone();
        // La copie ne dit pas si l'élément est désactivé ; sa poignée, si.
        let disabled = if item.item.is_some() { item.disabled } else { MaybeProp::default() };
        render()
            .slot("sortable-item")
            .attrs([
                ("data-value", Signal::derive(move || Some(id.clone()))),
                ("data-dragging", Signal::derive(move || Some(held.get().to_string()))),
                ("data-disabled", Signal::derive(move || disabled.get().map(|disabled| disabled.to_string()))),
            ])
            .class(class)
            .around(move |_| view! { <Provider value=item>{children()}</Provider> }.into_any())
    };
    let nothing = || Some(Box::new(|| ().into_any()) as Children);

    let (copy_root, copy_children) = (root.clone(), children.clone());
    let draw = move |level: &'static str| {
        let class = Signal::derive(move || cn!(class.get().unwrap_or_default(), level));
        let item = ItemContext { item: None, disabled: Some(false).into() };
        copy_root(Signal::stored(true), class, item, copy_children.clone()).view(nothing())
    };
    // Une liste dans une liste : ses éléments suivent la copie de celui qui les contient.
    if use_context::<InCopy>().is_some() {
        return draw("");
    }
    let copy: DrawItem = Arc::new(move || draw("z-50"));
    let item = context.list.item(value.clone());
    let key = value.clone();
    context.copies.update_value(|all| {
        all.retain(|(id, _)| *id != value);
        all.push((value, Arc::clone(&copy)));
    });
    on_cleanup(move || {
        // Un nouvel élément a pu reprendre cet identifiant.
        context.copies.try_update_value(|all| all.retain(|(id, own)| *id != key || !Arc::ptr_eq(own, &copy)));
    });
    item.follow();
    let held = Memo::new(move |_| item.is_dragging());
    let locked = Signal::derive(move || disabled.get().unwrap_or(false));
    let class = Signal::derive(move || {
        cn!(
            if held.get() { "opacity-50 z-50" } else { "" },
            if locked.get() { "opacity-50" } else { "" },
            class.get().unwrap_or_default()
        )
    });
    root(held.into(), class, ItemContext { item: Some(item), disabled }, children)
        .with(item.describe(locked).into_any_attr())
        .with(item.slot.capture())
        .view(nothing())
}

/// Poignée par laquelle on prend un [`SortableItem`].
#[component]
pub fn SortableItemHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Montre une main au survol.
    #[prop(default = true)]
    cursor: bool,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ItemContext { item, disabled } = expect_context::<ItemContext>();
    let held = Memo::new(move |_| item.is_none_or(|item| item.is_dragging()));
    let hand = move || match (cursor, held.get()) {
        (false, _) => "",
        (true, true) => "cursor-grabbing!",
        (true, false) => "cursor-grab!",
    };
    let root = render
        .unwrap_or_else(As::div)
        .slot("sortable-item-handle")
        .attrs([
            ("data-dragging", Signal::derive(move || Some(held.get().to_string()))),
            ("data-disabled", Signal::derive(move || disabled.get().map(|disabled| disabled.to_string()))),
        ])
        .class(Signal::derive(move || cn!(hand(), class.get().unwrap_or_default())));
    match item {
        Some(item) => root.with(item.handle(Signal::derive(move || disabled.get().unwrap_or(false))).into_any_attr()),
        None => root,
    }
    .view(children)
}

/// Seconde copie flottante, dessinée par l'appelant : elle s'ajoute à celle de [`Sortable`].
///
/// À placer dans la liste. Son contenu reçoit l'identifiant de l'élément tenu.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::SortableOverlay;
/// # fn demo() -> impl IntoView {
/// view! { <SortableOverlay let:value>"Moving " {value}</SortableOverlay> }
/// # }
/// ```
#[component]
pub fn SortableOverlay<F, V>(#[prop(into, optional)] class: MaybeProp<String>, children: F) -> impl IntoView
where
    F: Fn(String) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let context = expect_context::<SortableContext>();
    let class = Signal::derive(move || Some(cn!("z-50 cursor-grabbing", class.get().unwrap_or_default())));
    let children = Arc::new(children);
    context.list.area.overlay(OverlayLook { class: class.into(), landing: Some("0.4") }, move |active| {
        let children = Arc::clone(&children);
        view! { <Provider value=InCopy>{children(active)}</Provider> }.into_any()
    });
}
