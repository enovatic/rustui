//! Arborescence repliable (ReUI `tree`), avec le comportement de `@headless-tree/core` (MIT).

mod drag;

pub use drag::{TreeDrag, TreeDropSlot, TreeDropTarget};

use crate::Icon;
use crate::cn;
use crate::icons::lucide;
use crate::overlay::dom::{Slot, cleanup, listen};
use crate::render::As;
use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusEvent, HtmlElement, HtmlInputElement, KeyboardEvent, MouseEvent, ScrollIntoViewOptions};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

/// Réglages de [`use_tree`].
pub struct TreeOptions<T: 'static> {
    /// Identifiant de la racine. Elle n'est pas affichée, seuls ses descendants le sont.
    pub root_item_id: String,
    /// Donnée d'un élément, d'après son identifiant.
    pub get_item: Arc<dyn Fn(&str) -> T + Send + Sync>,
    /// Nom d'un élément, affiché et lu par les lecteurs d'écran.
    pub get_item_name: Arc<dyn Fn(&T) -> String + Send + Sync>,
    /// Identifiants des enfants d'un élément, dans l'ordre.
    pub get_children: Arc<dyn Fn(&T) -> Vec<String> + Send + Sync>,
    /// Dit si un élément se déplie. Par défaut, ceux qui ont des enfants.
    pub is_item_folder: Arc<dyn Fn(&T) -> bool + Send + Sync>,
    /// Éléments dépliés au départ.
    pub expanded_items: Vec<String>,
    /// Élément que Tab atteint au départ. Par défaut, le premier.
    pub focused_item: Option<String>,
    /// Permet de sélectionner : clic, Ctrl ou Maj et clic, Ctrl + Espace, Maj et flèches, Ctrl + A.
    pub selectable: bool,
    /// Éléments sélectionnés au départ. Ne compte que si `selectable` est vrai.
    pub selected_items: Vec<String>,
    /// Sélection imposée : les clics et les raccourcis ne la changent plus.
    pub selection: Option<Signal<Vec<String>>>,
    /// Appelé avec l'identifiant de l'élément cliqué, ou validé au clavier.
    pub on_primary_action: Option<Callback<String>>,
    /// Déplacement des éléments, à la souris et au clavier.
    pub drag: Option<TreeDrag>,
}

impl<T> Clone for TreeOptions<T> {
    fn clone(&self) -> Self {
        Self {
            root_item_id: self.root_item_id.clone(),
            get_item: self.get_item.clone(),
            get_item_name: self.get_item_name.clone(),
            get_children: self.get_children.clone(),
            is_item_folder: self.is_item_folder.clone(),
            expanded_items: self.expanded_items.clone(),
            focused_item: self.focused_item.clone(),
            selectable: self.selectable,
            selected_items: self.selected_items.clone(),
            selection: self.selection,
            on_primary_action: self.on_primary_action,
            drag: self.drag.clone(),
        }
    }
}

impl<T: 'static> TreeOptions<T> {
    /// Réglages indispensables, les autres gardant leur valeur par défaut.
    pub fn new<C: ToString>(
        root_item_id: impl Into<String>,
        get_item: impl Fn(&str) -> T + Send + Sync + 'static,
        get_item_name: impl Fn(&T) -> String + Send + Sync + 'static,
        get_children: impl Fn(&T) -> Vec<C> + Clone + Send + Sync + 'static,
    ) -> Self {
        let children = get_children.clone();
        Self {
            root_item_id: root_item_id.into(),
            get_item: Arc::new(get_item),
            get_item_name: Arc::new(get_item_name),
            get_children: Arc::new(move |item| children(item).iter().map(C::to_string).collect()),
            is_item_folder: Arc::new(move |item| !get_children(item).is_empty()),
            expanded_items: Vec::new(),
            focused_item: None,
            selectable: false,
            selected_items: Vec::new(),
            selection: None,
            on_primary_action: None,
            drag: None,
        }
    }
}

/// Place d'un élément affiché.
#[derive(Clone, PartialEq)]
struct Place {
    id: String,
    parent: String,
    level: usize,
    position: usize,
    set_size: usize,
}

/// Arborescence rendue par [`use_tree`].
pub struct TreeInstance<T: 'static> {
    options: StoredValue<TreeOptions<T>>,
    expanded: RwSignal<Vec<String>>,
    focused: RwSignal<Option<String>>,
    selected: RwSignal<Vec<String>>,
    imposed: Option<Signal<Vec<String>>>,
    places: Memo<Vec<Place>>,
    elements: StoredValue<HashMap<String, Slot>>,
    /// Point de départ d'une sélection étendue avec Maj.
    anchor: StoredValue<Option<String>>,
    root: Slot,
    /// Décalage d'un niveau, donné par [`Tree`].
    indent: StoredValue<Signal<u32>>,
    dragging: RwSignal<Option<drag::Dragging>>,
    hover: StoredValue<drag::Hover>,
}

impl<T> Clone for TreeInstance<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for TreeInstance<T> {}

/// Prépare une arborescence, à donner à [`Tree`].
///
/// Les fonctions de [`TreeOptions`] peuvent lire des signaux : l'affichage suit.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::{Tree, TreeItem, TreeItemLabel, TreeOptions, use_tree};
/// # fn demo() -> impl IntoView {
/// let children = |id: &String| match id.as_str() {
///     "root" => vec!["src", "README.md"],
///     "src" => vec!["main.rs"],
///     _ => vec![],
/// };
/// let tree = use_tree(TreeOptions {
///     expanded_items: vec!["src".to_string()],
///     ..TreeOptions::new("root", |id| id.to_string(), |id| id.clone(), children)
/// });
/// view! {
///     <Tree tree=tree>
///         <For each=move || tree.items() key=|item| item.id() let:item>
///             <TreeItem item=item>
///                 <TreeItemLabel />
///             </TreeItem>
///         </For>
///     </Tree>
/// }
/// # }
/// ```
pub fn use_tree<T: Send + Sync + 'static>(options: TreeOptions<T>) -> TreeInstance<T> {
    let expanded = RwSignal::new(options.expanded_items.clone());
    let selected = RwSignal::new(options.selected_items.clone());
    let focused = RwSignal::new(options.focused_item.clone());
    let imposed = options.selection;
    let options = StoredValue::new(options);
    let places = Memo::new(move |_| {
        let options = options.get_value();
        expanded.with(|expanded| places_of(&options.root_item_id, expanded, &|id| children_of(&options, id)))
    });
    TreeInstance {
        options,
        expanded,
        focused,
        selected,
        imposed,
        places,
        elements: StoredValue::default(),
        anchor: StoredValue::default(),
        root: Slot::new(),
        indent: StoredValue::new(Signal::stored(20)),
        dragging: RwSignal::new(None),
        hover: StoredValue::default(),
    }
}

fn children_of<T>(options: &TreeOptions<T>, id: &str) -> Vec<String> {
    (options.get_children)(&(options.get_item)(id))
}

/// Éléments visibles, de haut en bas.
fn places_of(root: &str, expanded: &[String], children: &dyn Fn(&str) -> Vec<String>) -> Vec<Place> {
    fn add(
        parent: &str,
        path: &mut Vec<String>,
        expanded: &[String],
        children: &dyn Fn(&str) -> Vec<String>,
        out: &mut Vec<Place>,
    ) {
        path.push(parent.to_string());
        let ids = children(parent);
        for (position, id) in ids.iter().enumerate() {
            // Un élément qui se contient lui-même déplierait sans fin.
            if path.contains(id) {
                continue;
            }
            out.push(Place {
                id: id.clone(),
                parent: parent.to_string(),
                level: path.len() - 1,
                position,
                set_size: ids.len(),
            });
            if expanded.contains(id) {
                add(id, path, expanded, children, out);
            }
        }
        path.pop();
    }
    let mut out = Vec::new();
    add(root, &mut Vec::new(), expanded, children, &mut out);
    out
}

impl<T: Send + Sync + 'static> TreeInstance<T> {
    /// Éléments visibles, de haut en bas.
    pub fn items(self) -> Vec<TreeItemInstance<T>> {
        self.places.with(|places| places.iter().map(|place| self.item(place.id.clone())).collect())
    }

    /// Élément d'après son identifiant, visible ou non.
    pub fn item(self, id: impl Into<String>) -> TreeItemInstance<T> {
        TreeItemInstance { tree: self, id: id.into() }
    }

    /// Identifiants des éléments dépliés.
    pub fn expanded_items(self) -> Vec<String> {
        self.expanded.get()
    }

    /// Identifiants des éléments sélectionnés.
    pub fn selected_items(self) -> Vec<String> {
        self.imposed.map_or_else(|| self.selected.get(), |imposed| imposed.get())
    }

    /// Remplace la sélection, sauf si elle est imposée.
    pub fn set_selected_items(self, ids: Vec<String>) {
        self.selected.set(ids);
    }

    /// Déplie tous les éléments.
    pub fn expand_all(self) {
        untrack(|| {
            for item in self.items() {
                item.expand_all();
            }
        });
    }

    /// Replie tous les éléments.
    pub fn collapse_all(self) {
        self.expanded.set(Vec::new());
    }

    /// Élément qui reçoit le focus avec Tab.
    pub fn focused_item(self) -> Option<TreeItemInstance<T>> {
        let first = || self.places.with(|places| places.first().map(|place| place.id.clone()));
        self.focused.get().or_else(first).map(|id| self.item(id))
    }

    fn index_of(self, id: &str) -> Option<usize> {
        self.places.with_untracked(|places| places.iter().position(|place| place.id == id))
    }

    fn at(self, index: usize) -> Option<TreeItemInstance<T>> {
        self.places.with_untracked(|places| places.get(index).map(|place| self.item(place.id.clone())))
    }

    fn last(self) -> usize {
        self.places.with_untracked(Vec::len).saturating_sub(1)
    }

    /// Rend active la ligne à `index`, et lui donne le focus.
    fn move_to(self, index: usize) {
        if let Some(item) = self.at(index) {
            item.set_focused();
        }
        self.follow_focus();
    }

    fn step(self, down: bool) {
        let Some(item) = untrack(|| self.focused_item()) else { return };
        let index = self.index_of(&item.id);
        self.move_to(match (down, index) {
            (true, Some(index)) => (index + 1).min(self.last()),
            (true, None) => 0,
            (false, index) => index.unwrap_or(0).saturating_sub(1),
        });
    }

    /// Donne le focus à l'élément actif, au besoin après l'avoir attendu.
    fn follow_focus(self) {
        fn wait<T: Send + Sync + 'static>(tree: TreeInstance<T>, left: u32) {
            let next = move || {
                let Some(focused) = tree.focused.try_get_untracked() else { return };
                let item = focused.map(|id| tree.item(id)).or_else(|| tree.at(0));
                let el = item.and_then(|item| item.element());
                match el.or_else(|| (left == 0).then(|| tree.restart()).flatten()) {
                    Some(el) => drop(el.focus()),
                    None if left > 0 => wait(tree, left - 1),
                    None => {}
                }
            };
            set_timeout(next, Duration::from_millis(20));
        }
        wait(self, 24);
    }

    /// L'élément actif a disparu : le premier prend sa place.
    fn restart(self) -> Option<HtmlElement> {
        let first = self.at(0)?;
        first.set_focused();
        first.element()
    }

    fn select_beside(self, below: bool) {
        let Some(item) = untrack(|| self.focused_item()) else { return };
        let Some(index) = self.index_of(&item.id) else { return };
        let beside = if below { Some(index + 1) } else { index.checked_sub(1) };
        let Some(beside) = beside.and_then(|index| self.at(index)) else { return };
        if untrack(|| item.is_selected() && beside.is_selected()) {
            item.deselect()
        } else {
            beside.select()
        }
        beside.set_focused();
        self.follow_focus();
    }

    /// Raccourci correspondant aux touches enfoncées.
    fn press(self, pressed: &BTreeSet<String>, ev: &KeyboardEvent, fresh: bool) {
        let typing = ev.target().is_some_and(|target| target.is_instance_of::<HtmlInputElement>());
        let held = |names: [&str; 2]| names.iter().any(|name| pressed.contains(*name));
        let keys: Vec<&str> = pressed.iter().map(String::as_str).collect();
        let focused = || untrack(|| self.focused_item());
        if typing || self.press_drag(&keys, ev, fresh) {
            return;
        }
        match keys[..] {
            ["ArrowDown"] => {
                ev.prevent_default();
                self.step(true);
            }
            ["ArrowUp"] => {
                ev.prevent_default();
                self.step(false);
            }
            ["ArrowRight"] => {
                let Some(item) = focused() else { return };
                if untrack(|| item.is_expanded() || !item.is_folder()) { self.step(true) } else { item.expand() }
            }
            ["ArrowLeft"] => {
                let Some(item) = focused() else { return };
                let (open, level) = untrack(|| (item.is_expanded() && item.is_folder(), item.level()));
                if open || level == 0 {
                    return item.collapse();
                }
                if let Some(parent) = untrack(|| item.parent()) {
                    parent.set_focused();
                }
                self.follow_focus();
            }
            ["Home"] if fresh => self.move_to(0),
            ["End"] if fresh => self.move_to(self.last()),
            [_, _] if fresh && self.options.with_value(|options| options.selectable) => {
                let (control, shift) = (held(["ControlLeft", "ControlRight"]), held(["ShiftLeft", "ShiftRight"]));
                if control && pressed.contains("Space") {
                    ev.prevent_default();
                    if let Some(item) = focused() {
                        item.toggle_select();
                    }
                } else if control && pressed.contains("KeyA") {
                    ev.prevent_default();
                    let all =
                        self.places.with_untracked(|places| places.iter().map(|place| place.id.clone()).collect());
                    self.selected.set(all);
                } else if shift && pressed.contains("ArrowUp") {
                    self.select_beside(false);
                } else if shift && pressed.contains("ArrowDown") {
                    self.select_beside(true);
                }
            }
            _ => {}
        }
    }

    /// Branche les raccourcis clavier sur l'arborescence.
    fn listen_keys(self) {
        const MODIFIERS: [&str; 12] = [
            "MetaLeft",
            "MetaRight",
            "Meta",
            "ControlLeft",
            "ControlRight",
            "Control",
            "AltLeft",
            "AltRight",
            "Alt",
            "ShiftLeft",
            "ShiftRight",
            "Shift",
        ];
        // Les touches sont suivies une à une : un raccourci ne part que si elles sont seules enfoncées.
        fn code(ev: &KeyboardEvent) -> String {
            Some(ev.code()).filter(|code| !code.is_empty() && code != "Unidentified").unwrap_or_else(|| ev.key())
        }
        let pressed = StoredValue::new(BTreeSet::<String>::new());
        Effect::new(move |_| {
            let Some(el) = self.root.get() else { return };
            let down = move |ev: KeyboardEvent| {
                let code = code(&ev);
                let fresh = pressed.try_update_value(|pressed| code.is_empty() || pressed.insert(code.clone()));
                self.press(&pressed.get_value(), &ev, fresh.unwrap_or(true));
                if ev.target().is_some_and(|target| target.is_instance_of::<HtmlInputElement>()) {
                    pressed.update_value(|pressed| {
                        pressed.remove(&code);
                    });
                }
            };
            let up = move |ev: KeyboardEvent| {
                let code = code(&ev);
                pressed.try_update_value(|pressed| {
                    // Tant que Cmd est enfoncé, macOS n'annonce pas le relâchement des autres touches.
                    if MODIFIERS.contains(&code.as_str()) {
                        pressed.retain(|key| MODIFIERS.contains(&key.as_str()));
                    }
                    pressed.remove(&code);
                });
            };
            let reset = move |_: FocusEvent| {
                pressed.try_update_value(BTreeSet::clear);
            };
            let listeners = [
                listen(&el, "keydown", false, down),
                listen(&document(), "keyup", false, up),
                listen(&window(), "focus", false, reset),
            ];
            cleanup(move || drop(listeners));
        });
    }
}

/// Élément d'une [`TreeInstance`].
pub struct TreeItemInstance<T: 'static> {
    tree: TreeInstance<T>,
    id: String,
}

impl<T> Clone for TreeItemInstance<T> {
    fn clone(&self) -> Self {
        Self { tree: self.tree, id: self.id.clone() }
    }
}

impl<T: Send + Sync + 'static> TreeItemInstance<T> {
    /// Identifiant de l'élément.
    pub fn id(&self) -> String {
        self.id.clone()
    }

    /// Donnée de l'élément.
    pub fn data(&self) -> T {
        let get = self.tree.options.with_value(|options| options.get_item.clone());
        get(&self.id)
    }

    /// Nom de l'élément.
    pub fn name(&self) -> String {
        let name = self.tree.options.with_value(|options| options.get_item_name.clone());
        name(&self.data())
    }

    /// Vrai si l'élément se déplie.
    pub fn is_folder(&self) -> bool {
        let (root, folder) =
            self.tree.options.with_value(|options| (options.root_item_id == self.id, options.is_item_folder.clone()));
        root || folder(&self.data())
    }

    /// Vrai si l'élément est déplié.
    pub fn is_expanded(&self) -> bool {
        self.tree.expanded.with(|expanded| expanded.contains(&self.id))
    }

    /// Vrai si l'élément est celui que Tab atteint.
    pub fn is_focused(&self) -> bool {
        self.tree.focused.with(|focused| match focused {
            Some(focused) => *focused == self.id,
            None => self.tree.places.with(|places| places.first().is_some_and(|place| place.id == self.id)),
        })
    }

    /// Vrai si l'élément est sélectionné.
    pub fn is_selected(&self) -> bool {
        let holds = |selected: &Vec<String>| selected.contains(&self.id);
        self.tree.imposed.map_or_else(|| self.tree.selected.with(holds), |imposed| imposed.with(holds))
    }

    /// Exécute l'action de l'élément, comme un clic.
    pub fn primary_action(&self) {
        if let Some(action) = self.tree.options.with_value(|options| options.on_primary_action) {
            action.run(self.id.clone());
        }
    }

    /// Rang parmi les éléments du même parent, à partir de 0.
    pub fn index_in_parent(&self) -> usize {
        self.place(|place| place.position).unwrap_or(0)
    }

    /// Profondeur, à partir de 0.
    pub fn level(&self) -> usize {
        self.place(|place| place.level).unwrap_or(0)
    }

    /// Élément qui contient celui-ci. Aucun au premier niveau.
    pub fn parent(&self) -> Option<Self> {
        let parent = self.place(|place| place.parent.clone())?;
        let root = self.tree.options.with_value(|options| options.root_item_id == parent);
        (!root).then(|| self.tree.item(parent))
    }

    /// Éléments contenus, visibles ou non.
    pub fn children(&self) -> Vec<Self> {
        let options = self.tree.options.get_value();
        children_of(&options, &self.id).into_iter().map(|id| self.tree.item(id)).collect()
    }

    /// Élément HTML de la ligne, quand elle est affichée.
    pub fn element(&self) -> Option<HtmlElement> {
        self.tree.elements.try_with_value(|elements| elements.get(&self.id).and_then(|slot| slot.peek())).flatten()
    }

    /// Déplie l'élément.
    pub fn expand(&self) {
        if untrack(|| self.is_folder() && !self.is_expanded()) {
            self.tree.expanded.update(|expanded| expanded.push(self.id.clone()));
        }
    }

    /// Replie l'élément.
    pub fn collapse(&self) {
        if untrack(|| self.is_folder() && self.is_expanded()) {
            self.tree.expanded.update(|expanded| expanded.retain(|id| *id != self.id));
        }
    }

    /// Déplie l'élément et tout ce qu'il contient.
    pub fn expand_all(&self) {
        if untrack(|| self.is_folder()) {
            self.expand();
            untrack(|| self.children()).iter().for_each(Self::expand_all);
        }
    }

    /// Replie l'élément et tout ce qu'il contient.
    pub fn collapse_all(&self) {
        if untrack(|| self.is_expanded()) {
            untrack(|| self.children()).iter().for_each(Self::collapse_all);
            self.collapse();
        }
    }

    /// Fait de cet élément celui que Tab atteint.
    pub fn set_focused(&self) {
        self.tree.focused.set(Some(self.id.clone()));
    }

    /// Fait défiler jusqu'à l'élément, s'il est affiché.
    pub fn scroll_into_view(&self) {
        if let Some(el) = self.element() {
            let options = ScrollIntoViewOptions::new();
            options.set_block(leptos::web_sys::ScrollLogicalPosition::Nearest);
            el.scroll_into_view_with_scroll_into_view_options(&options);
        }
    }

    /// Ajoute l'élément à la sélection.
    pub fn select(&self) {
        if !untrack(|| self.is_selected()) {
            self.tree.selected.update(|selected| selected.push(self.id.clone()));
        }
    }

    /// Retire l'élément de la sélection.
    pub fn deselect(&self) {
        self.tree.selected.update(|selected| selected.retain(|id| *id != self.id));
    }

    /// Ajoute ou retire l'élément de la sélection.
    pub fn toggle_select(&self) {
        if untrack(|| self.is_selected()) { self.deselect() } else { self.select() }
    }

    fn place<R>(&self, read: impl FnOnce(&Place) -> R) -> Option<R> {
        self.tree.places.with(|places| places.iter().find(|place| place.id == self.id).map(read))
    }

    /// Étend la sélection du dernier élément cliqué jusqu'à celui-ci.
    fn select_up_to(&self, keep: bool) {
        let Some(anchor) = self.tree.anchor.get_value() else {
            self.tree.anchor.set_value(Some(self.id.clone()));
            return self.tree.selected.set(vec![self.id.clone()]);
        };
        let (here, there) = (self.tree.index_of(&self.id).unwrap_or(0), self.tree.index_of(&anchor).unwrap_or(0));
        let reached = self.tree.places.with_untracked(|places| {
            places[here.min(there)..=here.max(there)].iter().map(|place| place.id.clone()).collect::<Vec<_>>()
        });
        self.tree.selected.update(|selected| {
            if !keep {
                selected.clear();
            }
            for id in reached {
                if !selected.contains(&id) {
                    selected.push(id);
                }
            }
        });
    }

    fn click(&self, ev: &MouseEvent) {
        let selectable = self.tree.options.with_value(|options| options.selectable);
        let control = ev.ctrl_key() || ev.meta_key();
        if selectable {
            match (ev.shift_key(), control) {
                (true, control) => self.select_up_to(control),
                (false, true) => self.toggle_select(),
                (false, false) => self.tree.selected.set(vec![self.id.clone()]),
            }
            if !ev.shift_key() {
                self.tree.anchor.set_value(Some(self.id.clone()));
            }
        }
        self.set_focused();
        self.primary_action();
        if control || ev.shift_key() || !untrack(|| self.is_folder()) {
            return;
        }
        if untrack(|| self.is_expanded()) { self.collapse() } else { self.expand() }
    }
}

/// Signe placé devant les éléments qui se déplient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeToggleIcon {
    /// Chevron, qui tourne quand l'élément est replié.
    #[default]
    Chevron,
    /// Plus ou moins.
    PlusMinus,
}

#[derive(Clone, Copy)]
struct TreeContext {
    indent: Signal<u32>,
    toggle_icon: Signal<TreeToggleIcon>,
    /// Trait d'insertion. Vide si les éléments ne se déplacent pas.
    line: Option<Signal<Option<drag::Line>>>,
}

#[derive(Clone, Copy)]
struct CurrentItem {
    folder: Signal<bool>,
    expanded: Signal<bool>,
    name: Signal<String>,
}

/// Arborescence. Ses lignes sont des [`TreeItem`], une par élément de [`TreeInstance::items`].
#[component]
pub fn Tree<T: Send + Sync + 'static>(
    /// Arborescence rendue par [`use_tree`].
    tree: TreeInstance<T>,
    /// Décalage d'un niveau, en pixels.
    #[prop(into, default = Signal::stored(20))]
    indent: Signal<u32>,
    /// Signe des éléments qui se déplient.
    #[prop(into, optional)]
    toggle_icon_type: Signal<TreeToggleIcon>,
    /// Nom de l'arborescence, pour les lecteurs d'écran.
    #[prop(into, optional)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    tree.indent.set_value(indent);
    tree.listen_keys();
    tree.listen_drag();
    let drags = tree.can_be_dragged();
    let line = drags.then(|| Signal::derive(move || tree.line()));
    let context = TreeContext { indent, toggle_icon: toggle_icon_type, line };
    view! {
        <div
            data-slot="tree"
            class=move || cn!("flex flex-col", class.get().unwrap_or_default())
            role="tree"
            aria-label=label
            style:position=drags.then_some("relative")
            style:--tree-indent=move || format!("{}px", indent.get())
            {..tree.root.capture()}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// Ligne d'une [`Tree`]. Sans `render`, c'est un bouton.
#[component]
pub fn TreeItem<T: Send + Sync + 'static>(
    /// Élément de [`TreeInstance::items`].
    item: TreeItemInstance<T>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    children: Children,
) -> impl IntoView {
    let TreeContext { indent, .. } = expect_context();
    let tree = item.tree;
    let el = Slot::new();
    tree.elements.update_value(|elements| {
        elements.insert(item.id(), el);
    });
    let id = item.id();
    on_cleanup(move || {
        tree.elements.try_update_value(|elements| {
            if elements.get(&id) == Some(&el) {
                elements.remove(&id);
            }
        });
    });

    let item = StoredValue::new(item);
    let folder = Signal::derive(move || item.with_value(|item| item.is_folder()));
    let expanded = Signal::derive(move || item.with_value(|item| item.is_expanded()));
    let name = Signal::derive(move || item.with_value(|item| item.name()));
    let focused = Signal::derive(move || item.with_value(|item| item.is_focused()));
    let selectable = tree.options.with_value(|options| options.selectable);
    let selected = Signal::derive(move || selectable && item.with_value(|item| item.is_selected()));
    // Une ligne repliée garde sa dernière place jusqu'à son retrait.
    let place = Memo::new(move |last: Option<&(usize, usize, usize)>| {
        item.with_value(|item| item.place(|place| (place.level, place.position, place.set_size)))
            .or(last.copied())
            .unwrap_or_default()
    });
    let text = |read: fn((usize, usize, usize)) -> usize| Signal::derive(move || Some(read(place.get()).to_string()));
    let flag = |value: Signal<bool>| Signal::derive(move || Some(value.get().to_string()));
    let base = "z-10 ps-(--tree-padding) outline-hidden select-none not-last:pb-0.5 focus:z-20 data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
    tree.draggable(render.unwrap_or_else(|| As::button().attr("type", "button")), item)
        .slot("tree-item")
        .class(Signal::derive(move || cn!(base, class.get().unwrap_or_default())))
        .attrs([
            (
                "style",
                Signal::derive(move || Some(format!("--tree-padding: {}px;", place.get().0 as u32 * indent.get()))),
            ),
            ("data-focus", flag(focused)),
            ("data-folder", flag(folder)),
            ("data-selected", Signal::derive(move || selectable.then(|| selected.get().to_string()))),
            ("role", Signal::stored(Some("treeitem".to_string()))),
            ("aria-setsize", text(|place| place.2)),
            ("aria-posinset", text(|place| place.1 + 1)),
            ("aria-selected", flag(selected)),
            ("aria-label", Signal::derive(move || Some(name.get()))),
            ("aria-level", text(|place| place.0 + 1)),
            ("aria-expanded", Signal::derive(move || folder.get().then(|| expanded.get().to_string()))),
            ("tabindex", Signal::derive(move || Some(if focused.get() { "0" } else { "-1" }.to_string()))),
        ])
        .on(leptos::ev::click, move |ev| item.with_value(|item| item.click(&ev)))
        .with(el.capture().into_any_attr())
        .around(move |children| {
            view! { <Provider value=CurrentItem { folder, expanded, name }>{children()}</Provider> }.into_any()
        })
        .view(Some(children))
}

/// Libellé d'un [`TreeItem`], précédé du signe de dépliage. Sans enfants, c'est le nom de l'élément.
#[component]
pub fn TreeItemLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let CurrentItem { folder, expanded, name } = expect_context();
    let TreeContext { toggle_icon, .. } = expect_context();
    let base = cn!(
        "in-focus-visible:ring-ring/50 bg-background hover:bg-accent in-data-[selected=true]:bg-accent in-data-[selected=true]:text-accent-foreground in-data-[drag-target=true]:bg-accent flex items-center gap-1 transition-colors not-in-data-[folder=true]:ps-7 in-focus-visible:ring-[3px] in-data-[search-match=true]:bg-blue-50! [&_svg]:pointer-events-none [&_svg]:shrink-0",
        "style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-2xl style-rhea:rounded-xl style-sera:rounded-none",
        "py-1.5 px-2 text-sm"
    );
    let sign = move || match toggle_icon.get() {
        TreeToggleIcon::Chevron => view! {
            <Icon
                icon=lucide::CHEVRON_DOWN_ICON
                class="text-muted-foreground size-4 in-aria-[expanded=false]:-rotate-90"
            />
        }
        .into_any(),
        TreeToggleIcon::PlusMinus => (move || {
            let icon = if expanded.get() { lucide::MINUS_ICON } else { lucide::PLUS_ICON };
            view! { <Icon icon class="text-muted-foreground size-3.5" stroke_width="1" /> }
        })
        .into_any(),
    };
    view! {
        <span data-slot="tree-item-label" class=move || cn!(base.clone(), class.get().unwrap_or_default())>
            {move || folder.get().then(sign)}
            {match children {
                Some(children) => children(),
                None => view! { {name} }.into_any(),
            }}
        </span>
    }
}

/// Trait qui montre où l'élément déplacé sera posé. À placer dans [`Tree`], après ses lignes ; il ne s'affiche que
/// pendant un déplacement, entre deux éléments.
#[component]
pub fn TreeDragLine(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    const CLASS: &str = "bg-primary before:bg-background before:border-primary absolute z-30 -mt-px h-0.5 w-[unset] before:absolute before:-top-[3px] before:left-0 before:size-2 before:border-2 before:rounded-full";
    let line = expect_context::<TreeContext>().line?;
    let style = move || line.get().map_or_else(|| "display: none;".to_string(), drag::Line::style);
    Some(view! { <div style=style class=move || cn!(CLASS, class.get().unwrap_or_default())></div> })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn children(id: &str) -> Vec<String> {
        let ids: &[&str] = match id {
            "root" => &["a", "b"],
            "a" => &["a1", "a2"],
            "a2" => &["a", "a3"],
            _ => &[],
        };
        ids.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn only_open_items_show_their_children() {
        let ids = |expanded: &[&str]| {
            let expanded: Vec<String> = expanded.iter().map(ToString::to_string).collect();
            places_of("root", &expanded, &children).iter().map(|p| format!("{}{}", p.id, p.level)).collect::<Vec<_>>()
        };
        assert_eq!(ids(&[]), ["a0", "b0"]);
        assert_eq!(ids(&["a"]), ["a0", "a11", "a21", "b0"]);
        // `a2` ne se déplie qu'avec `a`, et `a` n'est pas ajouté sous lui-même.
        assert_eq!(ids(&["a2"]), ["a0", "b0"]);
        assert_eq!(ids(&["a", "a2"]), ["a0", "a11", "a21", "a32", "b0"]);
    }
}
