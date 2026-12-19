//! Déplacement des éléments, à la souris et au clavier, d'après `drag-and-drop` et `keyboard-drag-and-drop` de
//! `@headless-tree/core` (MIT).

use super::{Place, TreeInstance, TreeItemInstance, children_of};
use crate::overlay::dom::{cleanup, listen};
use crate::render::As;
use leptos::ev;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use leptos::web_sys::{DragEvent, js_sys};
use std::sync::Arc;
use std::time::Duration;

type CanDrag = Arc<dyn Fn(&[String]) -> bool + Send + Sync>;
type CanDrop = Arc<dyn Fn(&[String], &TreeDropTarget) -> bool + Send + Sync>;

#[derive(Clone)]
enum OnDrop {
    Moved(Arc<dyn Fn(Vec<String>, TreeDropTarget) + Send + Sync>),
    Children(Arc<dyn Fn(String, Vec<String>) + Send + Sync>),
}

/// Déplacement des éléments d'une arborescence, à donner à [`TreeOptions::drag`](super::TreeOptions::drag).
///
/// À la souris, on tire une ligne. Au clavier, Ctrl + Maj + D prend l'élément actif ou la sélection, les flèches
/// changent sa place, Entrée le pose et Échap annule.
#[derive(Clone)]
pub struct TreeDrag {
    on_drop: OnDrop,
    can_drag: Option<CanDrag>,
    can_drop: Option<CanDrop>,
    can_reorder: bool,
    reorder_area: f64,
    open_delay: Duration,
    overwrites_selection: bool,
    keyboard: bool,
}

impl TreeDrag {
    fn with(on_drop: OnDrop) -> Self {
        Self {
            on_drop,
            can_drag: None,
            can_drop: None,
            can_reorder: true,
            reorder_area: 0.3,
            open_delay: Duration::from_millis(800),
            overwrites_selection: true,
            keyboard: true,
        }
    }

    /// `on_drop` reçoit les éléments posés et leur destination. À lui de changer les données.
    pub fn new(on_drop: impl Fn(Vec<String>, TreeDropTarget) + Send + Sync + 'static) -> Self {
        Self::with(OnDrop::Moved(Arc::new(on_drop)))
    }

    /// `on_change` reçoit chaque élément dont la liste d'enfants change, et sa nouvelle liste : d'abord les parents
    /// quittés, puis la destination.
    pub fn changing_children(on_change: impl Fn(String, Vec<String>) + Send + Sync + 'static) -> Self {
        Self::with(OnDrop::Children(Arc::new(on_change)))
    }

    /// Éléments que l'on peut prendre. Par défaut, tous.
    pub fn can_drag(mut self, can: impl Fn(&[String]) -> bool + Send + Sync + 'static) -> Self {
        self.can_drag = Some(Arc::new(can));
        self
    }

    /// Destinations acceptées. Par défaut, tous les éléments qui se déplient.
    pub fn can_drop(mut self, can: impl Fn(&[String], &TreeDropTarget) -> bool + Send + Sync + 'static) -> Self {
        self.can_drop = Some(Arc::new(can));
        self
    }

    /// Interdit de choisir une place entre deux éléments : on pose seulement sur un élément.
    pub fn only_into_items(mut self) -> Self {
        self.can_reorder = false;
        self
    }

    /// Part de la hauteur d'une ligne, en haut et en bas, où l'on pose avant ou après elle. Par défaut, 0,3.
    pub fn reorder_area(mut self, part: f64) -> Self {
        self.reorder_area = part;
        self
    }

    /// Attente au-dessus d'un élément replié avant qu'il se déplie. Zéro : jamais. Par défaut, 800 ms.
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.open_delay = delay;
        self
    }

    /// Prendre un élément hors de la sélection déplace la sélection, au lieu de la remplacer par lui.
    pub fn keep_selection(mut self) -> Self {
        self.overwrites_selection = false;
        self
    }

    /// Retire les raccourcis clavier du déplacement.
    pub fn without_keyboard(mut self) -> Self {
        self.keyboard = false;
        self
    }
}

/// Destination d'un déplacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeDropTarget {
    /// Élément qui reçoit les éléments déplacés.
    pub parent: String,
    /// Place parmi ses enfants. Vide quand on pose sur l'élément lui-même.
    pub slot: Option<TreeDropSlot>,
}

/// Place entre deux éléments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeDropSlot {
    /// Rang parmi les enfants actuels.
    pub child_index: usize,
    /// Rang une fois les éléments déplacés retirés de cette liste.
    pub insertion_index: usize,
    /// Ligne visible au-dessus de laquelle se trace le trait.
    line: usize,
    /// Niveau où il commence.
    level: usize,
}

impl TreeDropTarget {
    fn on(parent: &str) -> Self {
        Self { parent: parent.to_string(), slot: None }
    }
}

/// Déplacement en cours.
#[derive(Clone, PartialEq)]
pub(super) struct Dragging {
    items: Vec<String>,
    target: Option<TreeDropTarget>,
}

/// Dernier survol traité.
#[derive(Default)]
pub(super) struct Hover {
    over: Option<(String, Placement)>,
    allowed: bool,
    since: f64,
    opening: Option<TimeoutHandle>,
}

/// Trait d'insertion, en pixels depuis le coin de l'arborescence.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Line {
    top: f64,
    left: f64,
    width: f64,
}

impl Line {
    pub fn style(self) -> String {
        let Self { top, left, width } = self;
        format!("position: absolute; top: {top}px; left: {left}px; width: {width}px; pointer-events: none;")
    }
}

// ------------------------------------------------------------------ choix de la destination

#[derive(Clone, Copy, Debug, PartialEq)]
enum Placement {
    Above,
    Below,
    Inside,
    /// Après l'ancêtre de ce niveau, en sortant du dernier élément d'un groupe.
    Reparent(i32),
}

/// Position du pointeur dans une ligne : part de sa hauteur, et pixels depuis son début.
#[derive(Clone, Copy)]
struct Pointer {
    down: f64,
    across: f64,
}

/// Arborescence, réduite à ce que demande le choix d'une destination.
struct Map<'a> {
    root: &'a str,
    places: &'a [Place],
    expanded: &'a [String],
    children: &'a dyn Fn(&str) -> Vec<String>,
    dragged: &'a [String],
    accepts: &'a dyn Fn(&TreeDropTarget) -> bool,
    can_reorder: bool,
    reorder_area: f64,
    indent: f64,
}

impl Map<'_> {
    fn place(&self, id: &str) -> Option<&Place> {
        self.places.iter().find(|place| place.id == id)
    }

    fn line_of(&self, id: &str) -> Option<usize> {
        self.places.iter().position(|place| place.id == id)
    }

    /// La racine, qui n'est pas affichée, est au niveau -1.
    fn level(&self, id: &str) -> i32 {
        self.place(id).map_or(-1, |place| place.level as i32)
    }

    fn parent(&self, id: &str) -> Option<&str> {
        self.place(id).map(|place| place.parent.as_str())
    }

    fn is_inside(&self, id: &str, ancestor: &str) -> bool {
        self.parent(id).is_some_and(|parent| parent == ancestor || self.is_inside(parent, ancestor))
    }

    fn is_expanded(&self, id: &str) -> bool {
        self.expanded.iter().any(|open| open == id)
    }

    /// Dernier de son groupe, et replié : on peut en sortir vers la gauche.
    fn closes_group(&self, id: &str) -> bool {
        !self.is_expanded(id) && self.place(id).is_some_and(|place| place.position + 1 == place.set_size)
    }

    /// Niveau de la ligne qui suit.
    fn level_below(&self, id: &str) -> i32 {
        let below = self.line_of(id).and_then(|line| self.places.get(line + 1));
        below.map_or(0, |place| place.level as i32)
    }

    /// Un élément ne va ni dans lui-même, ni dans son contenu.
    fn can_drop(&self, target: &TreeDropTarget) -> bool {
        (self.accepts)(target)
            && !self.dragged.iter().any(|id| *id == target.parent || self.is_inside(&target.parent, id))
    }

    fn slot(&self, parent: &str, child_index: usize, line: usize, level: i32) -> TreeDropTarget {
        let children = (self.children)(parent);
        let before = children.iter().take(child_index).filter(|child| self.dragged.contains(child)).count();
        let slot =
            TreeDropSlot { child_index, insertion_index: child_index - before, line, level: level.max(0) as usize };
        TreeDropTarget { parent: parent.to_string(), slot: Some(slot) }
    }

    fn placement(&self, id: &str, at: Pointer, inside: bool) -> Placement {
        let into = if inside { Placement::Inside } else { Placement::Below };
        if !self.can_reorder {
            return into;
        }
        let area = if inside { self.reorder_area } else { 0.5 };
        if self.is_expanded(id) {
            return if at.down < area { Placement::Above } else { into };
        }
        if self.closes_group(id) && at.across < f64::from(self.level(id)) * self.indent {
            if at.down < 0.5 {
                return Placement::Above;
            }
            return Placement::Reparent(self.level_below(id).max((at.across / self.indent).floor() as i32));
        }
        if at.down < area {
            Placement::Above
        } else if at.down > 1.0 - area {
            Placement::Below
        } else {
            into
        }
    }

    /// Place juste après l'ancêtre de ce niveau.
    fn reparent(&self, id: &str, level: i32) -> Option<TreeDropTarget> {
        let mut ancestor = id;
        while self.level(ancestor) > level {
            ancestor = self.parent(ancestor)?;
        }
        let place = self.place(ancestor)?;
        Some(self.slot(&place.parent, place.position + 1, self.line_of(id)? + 1, level))
    }

    /// Destination visée au-dessus de cette ligne.
    fn aim(&self, id: &str, pointer: &dyn Fn(&str) -> Pointer, reorder: bool) -> TreeDropTarget {
        let itself = TreeDropTarget::on(id);
        let placement = self.placement(id, pointer(id), self.can_drop(&itself));
        let Some(place) = self.place(id) else { return itself };
        let parent = TreeDropTarget::on(&place.parent);
        let beside = self.can_drop(&parent);
        if !reorder && beside && placement != Placement::Inside {
            // Rester dans son propre parent ne change rien : la destination rendue sera refusée.
            let stays = self.dragged.iter().any(|id| self.is_inside(id, &place.parent));
            return if stays { itself } else { parent };
        }
        match placement {
            Placement::Inside => itself,
            _ if !beside => self.aim(&place.parent, pointer, false),
            Placement::Reparent(level) => self.reparent(id, level).unwrap_or(itself),
            _ => {
                let below = usize::from(placement != Placement::Above);
                let line = self.line_of(id).unwrap_or(0) + below;
                self.slot(&place.parent, place.position + below, line, place.level as i32)
            }
        }
    }

    /// Destination suivante au clavier, sans vérifier qu'elle est permise.
    fn step(&self, from: &TreeDropTarget, up: bool) -> Option<TreeDropTarget> {
        let shift = usize::from(!up);
        let Some(TreeDropSlot { line, level, .. }) = from.slot else {
            let id = from.parent.as_str();
            let (at, place) = (self.line_of(id)?, self.place(id)?);
            if self.is_expanded(id) && !up {
                return Some(self.slot(id, 0, at + 1, self.level(id) + 1));
            }
            return Some(self.slot(&place.parent, place.position + shift, at + shift, self.level(id)));
        };
        let level = level as i32;
        if let Some(above) = line.checked_sub(1).and_then(|above| self.places.get(above))
            && self.closes_group(&above.id)
        {
            if up && level < above.level as i32 {
                return self.reparent(&above.id, level + 1);
            }
            if !up && level > self.level_below(&above.id) && from.parent != self.root {
                return self.reparent(&above.id, level - 1);
            }
        }
        let next = self.places.get((line + shift).checked_sub(1)?)?;
        Some(TreeDropTarget::on(&next.id))
    }

    /// Prochaine destination permise.
    fn next(&self, from: &TreeDropTarget, up: bool) -> Option<TreeDropTarget> {
        let mut target = self.step(from, up)?;
        while (!self.can_reorder && target.slot.is_some()) || !self.can_drop(&target) {
            target = self.step(&target, up)?;
        }
        Some(target)
    }
}

// ------------------------------------------------------------------ gestes

impl<T: Send + Sync + 'static> TreeInstance<T> {
    fn drag_options(self) -> Option<TreeDrag> {
        self.options.with_value(|options| options.drag.clone())
    }

    pub(super) fn can_be_dragged(self) -> bool {
        self.options.with_value(|options| options.drag.is_some())
    }

    /// Vrai pendant un déplacement, à la souris ou au clavier.
    pub fn is_dragging(self) -> bool {
        self.dragging.with(Option::is_some)
    }

    /// Destination visée par le déplacement en cours.
    pub fn drop_target(self) -> Option<TreeDropTarget> {
        self.dragging.with(|dragging| dragging.as_ref()?.target.clone())
    }

    fn dragged(self) -> Vec<String> {
        self.dragging.with_untracked(|dragging| dragging.as_ref().map(|one| one.items.clone()).unwrap_or_default())
    }

    fn with_map<R>(self, drag: &TreeDrag, read: impl FnOnce(&Map) -> R) -> R {
        let options = self.options.get_value();
        let dragged = self.dragged();
        let accepts = |target: &TreeDropTarget| match &drag.can_drop {
            Some(can) => can(&dragged, target),
            None => self.item(target.parent.clone()).is_folder(),
        };
        untrack(|| {
            let (places, expanded) = (self.places.get(), self.expanded.get());
            read(&Map {
                root: &options.root_item_id,
                places: &places,
                expanded: &expanded,
                children: &|id| children_of(&options, id),
                dragged: &dragged,
                accepts: &accepts,
                can_reorder: drag.can_reorder,
                reorder_area: drag.reorder_area,
                indent: f64::from(self.indent.get_value().get()),
            })
        })
    }

    /// Pose les éléments sur une ligne ou entre deux, puis rend le focus au premier.
    fn drop_at(self, drag: &TreeDrag, items: Vec<String>, target: TreeDropTarget) {
        let first = items.first().cloned();
        self.apply(drag, items, target);
        if let Some(first) = first {
            self.item(first).set_focused();
        }
        self.follow_focus();
    }

    fn apply(self, drag: &TreeDrag, items: Vec<String>, target: TreeDropTarget) {
        match &drag.on_drop {
            OnDrop::Moved(moved) => moved(items, target),
            OnDrop::Children(change) => {
                let children = |id: &str| untrack(|| children_of(&self.options.get_value(), id));
                let mut parents: Vec<String> = Vec::new();
                for place in self.places.get_untracked().iter().filter(|place| items.contains(&place.id)) {
                    if !parents.contains(&place.parent) {
                        parents.push(place.parent.clone());
                    }
                }
                for parent in parents {
                    let mut left = children(&parent);
                    left.retain(|id| !items.contains(id));
                    change(parent, left);
                }
                let mut next = children(&target.parent);
                let at = target.slot.map_or(next.len(), |slot| slot.insertion_index.min(next.len()));
                next.splice(at..at, items);
                change(target.parent, next);
            }
        }
    }

    fn pointer(self, ev: &DragEvent, id: &str) -> Pointer {
        let Some(el) = self.item(id).element() else { return Pointer { down: 0.5, across: 0.0 } };
        let rect = el.get_bounding_client_rect();
        let style = window().get_computed_style(&el).ok().flatten();
        let rtl = style.and_then(|style| style.get_property_value("direction").ok()).is_some_and(|dir| dir == "rtl");
        let x = f64::from(ev.client_x());
        Pointer {
            down: (f64::from(ev.client_y()) - rect.top()) / rect.height(),
            across: if rtl { rect.right() - x } else { x - rect.left() },
        }
    }

    fn aim(self, drag: &TreeDrag, ev: &DragEvent, id: &str) -> TreeDropTarget {
        self.with_map(drag, |map| map.aim(id, &|id| self.pointer(ev, id), map.can_reorder))
    }

    fn start_drag(self, item: &TreeItemInstance<T>, ev: &DragEvent) {
        let Some(drag) = self.drag_options() else { return };
        let selectable = self.options.with_value(|options| options.selectable);
        let mut items = untrack(|| match selectable {
            true => self.selected_items(),
            false => self.focused_item().map(|item| item.id).into_iter().collect(),
        });
        if !items.contains(&item.id) && drag.overwrites_selection {
            items = vec![item.id.clone()];
            if selectable {
                self.set_selected_items(items.clone());
            }
        }
        if drag.can_drag.as_ref().is_some_and(|can| !can(&items)) {
            return ev.prevent_default();
        }
        self.dragging.set(Some(Dragging { items, target: None }));
    }

    fn drag_over(self, item: &TreeItemInstance<T>, ev: &DragEvent) {
        let Some(drag) = self.drag_options() else { return };
        ev.stop_propagation();
        let placement = self.with_map(&drag, |map| map.placement(&item.id, self.pointer(ev, &item.id), true));
        let over = Some((item.id.clone(), placement));
        let (same, allowed) = self.hover.with_value(|hover| (hover.over == over, hover.allowed));
        if same {
            if allowed {
                ev.prevent_default();
            }
            return;
        }
        self.hover.update_value(|hover| {
            hover.over = over.clone();
            hover.since = js_sys::Date::now();
        });
        if placement == Placement::Inside && untrack(|| item.is_folder() && !item.is_expanded()) {
            self.open_later(&drag, item.clone(), over);
        }
        let target = self.aim(&drag, ev, &item.id);
        // Sans élément pris ici, c'est un objet étranger à l'arborescence.
        let allowed = !self.dragged().is_empty() && self.with_map(&drag, |map| map.can_drop(&target));
        self.hover.update_value(|hover| hover.allowed = allowed);
        if allowed {
            self.set_target(Some(target));
            ev.prevent_default();
        }
    }

    fn set_target(self, target: Option<TreeDropTarget>) {
        self.dragging.try_update(|dragging| {
            if let Some(dragging) = dragging {
                dragging.target = target;
            }
        });
    }

    fn open_later(self, drag: &TreeDrag, item: TreeItemInstance<T>, over: Option<(String, Placement)>) {
        if drag.open_delay.is_zero() {
            return;
        }
        let open = move || {
            let still = self.hover.try_with_value(|hover| hover.over == over && hover.allowed);
            if still == Some(true) {
                item.expand();
            }
        };
        let timer = set_timeout_with_handle(open, drag.open_delay).ok();
        self.hover.update_value(|hover| {
            if let Some(old) = std::mem::replace(&mut hover.opening, timer) {
                old.clear();
            }
        });
    }

    fn drag_leave(self) {
        let quit = move || {
            // Le pointeur est passé à une autre ligne.
            let moved = self.hover.try_with_value(|hover| hover.since + 100.0 >= js_sys::Date::now());
            if moved == Some(false) {
                self.hover.update_value(|hover| hover.over = None);
                self.set_target(None);
            }
        };
        set_timeout(quit, Duration::from_millis(100));
    }

    fn drop_on_item(self, item: &TreeItemInstance<T>, ev: &DragEvent) {
        let Some(drag) = self.drag_options() else { return };
        ev.stop_propagation();
        let target = self.aim(&drag, ev, &item.id);
        let (items, allowed) = (self.dragged(), self.with_map(&drag, |map| map.can_drop(&target)));
        self.dragging.set(None);
        if !allowed || items.is_empty() {
            return;
        }
        ev.prevent_default();
        self.hover.update_value(|hover| hover.over = None);
        self.drop_at(&drag, items, target);
    }

    /// Posé dans l'arborescence, mais hors de ses lignes : à la fin de la racine.
    fn drop_on_root(self, ev: &DragEvent) {
        let Some(drag) = self.drag_options() else { return };
        let target = TreeDropTarget::on(&self.options.with_value(|options| options.root_item_id.clone()));
        let items = self.dragged();
        if items.is_empty() || !self.with_map(&drag, |map| map.can_drop(&target)) {
            return;
        }
        ev.prevent_default();
        self.hover.update_value(|hover| hover.over = None);
        self.apply(&drag, items, target);
    }

    /// Ce que le déplacement ajoute à une ligne.
    pub(super) fn draggable(self, render: As, item: StoredValue<TreeItemInstance<T>>) -> As {
        if !self.can_be_dragged() {
            return render;
        }
        let is_target = move || {
            let target = self.drop_target();
            item.with_value(|item| target.is_some_and(|target| target.parent == item.id)).to_string()
        };
        render
            .attrs([
                ("draggable", Signal::stored(Some("true".to_string()))),
                ("data-drag-target", Signal::derive(move || Some(is_target()))),
            ])
            .on(ev::dragstart, move |ev| item.with_value(|item| self.start_drag(item, &ev)))
            .on(ev::dragenter, |ev: DragEvent| ev.prevent_default())
            .on(ev::dragover, move |ev| item.with_value(|item| self.drag_over(item, &ev)))
            .on(ev::dragleave, move |_| self.drag_leave())
            .on(ev::drop, move |ev| item.with_value(|item| self.drop_on_item(item, &ev)))
    }

    /// Écoute ce qui se passe autour des lignes.
    pub(super) fn listen_drag(self) {
        if !self.can_be_dragged() {
            return;
        }
        Effect::new(move |_| {
            let Some(root) = self.root.get() else { return };
            let listeners = [
                listen(&root, "dragover", false, |ev: DragEvent| ev.prevent_default()),
                listen(&root, "drop", false, move |ev: DragEvent| self.drop_on_root(&ev)),
                listen(&window(), "dragend", false, move |_: DragEvent| {
                    self.dragging.try_set(None);
                }),
            ];
            cleanup(move || drop(listeners));
        });
    }

    /// Trait d'insertion du déplacement en cours.
    pub(super) fn line(self) -> Option<Line> {
        let slot = self.drop_target()?.slot?;
        let root = self.root.get()?.get_bounding_client_rect();
        let row = |line: usize| {
            let id = self.places.with(|places| places.get(line).map(|place| place.id.clone()))?;
            Some(self.item(id).element()?.get_bounding_client_rect())
        };
        let (rect, top) = match row(slot.line) {
            Some(rect) => (rect.clone(), rect.top()),
            None => row(slot.line.checked_sub(1)?).map(|rect| (rect.clone(), rect.bottom()))?,
        };
        let inset = slot.level as f64 * f64::from(self.indent.get_value().get());
        // Le rond qui ouvre le trait dépasse de 8 pixels.
        Some(Line {
            top: top - root.top() - 1.0,
            left: rect.left() + inset - root.left() - 8.0,
            width: rect.width() - inset + 8.0,
        })
    }

    // -------------------------------------------------------------- clavier

    /// Vrai si le déplacement au clavier vient de prendre les touches enfoncées.
    pub(super) fn press_drag(self, keys: &[&str], ev: &ev::KeyboardEvent, fresh: bool) -> bool {
        let Some(drag) = self.drag_options().filter(|drag| drag.keyboard) else { return false };
        if !self.dragging.with_untracked(Option::is_some) {
            let held = |names: &[&str]| names.iter().any(|name| keys.contains(name));
            let start = keys.len() == 3
                && fresh
                && held(&["ControlLeft", "ControlRight"])
                && held(&["ShiftLeft", "ShiftRight"])
                && held(&["KeyD"]);
            if start {
                ev.prevent_default();
                self.start_keyboard_drag(&drag);
            }
            return start;
        }
        match keys {
            ["ArrowUp"] | ["ArrowDown"] => {
                ev.prevent_default();
                self.move_drag(&drag, keys == ["ArrowUp"]);
            }
            ["Escape"] => self.dragging.set(None),
            ["Enter"] => {
                ev.prevent_default();
                ev.stop_propagation();
                self.complete_drag(&drag);
            }
            _ => return false,
        }
        true
    }

    fn start_keyboard_drag(self, drag: &TreeDrag) {
        let Some(focused) = untrack(|| self.focused_item()) else { return };
        let mut items = match self.options.with_value(|options| options.selectable) {
            true => untrack(|| self.selected_items()),
            false => Vec::new(),
        };
        if !items.contains(&focused.id) {
            items.push(focused.id.clone());
        }
        if drag.can_drag.as_ref().is_some_and(|can| !can(&items)) {
            return;
        }
        self.dragging.set(Some(Dragging { items, target: None }));
        if let Some(target) = self.with_map(drag, |map| map.next(&TreeDropTarget::on(&focused.id), false)) {
            self.show_target(target);
        }
    }

    fn move_drag(self, drag: &TreeDrag, up: bool) {
        let Some(from) = untrack(|| self.drop_target()) else { return };
        let Some(target) = self.with_map(drag, |map| map.next(&from, up)) else { return };
        if target.slot.is_none() {
            self.item(target.parent.clone()).set_focused();
        }
        self.show_target(target);
    }

    fn show_target(self, target: TreeDropTarget) {
        if target.slot.is_none() {
            self.item(target.parent.clone()).scroll_into_view();
        }
        self.set_target(Some(target));
    }

    fn complete_drag(self, drag: &TreeDrag) {
        let Some(target) = untrack(|| self.drop_target()) else { return };
        if !self.with_map(drag, |map| map.can_drop(&target)) {
            return;
        }
        let items = self.dragged();
        self.hover.update_value(|hover| hover.over = None);
        self.dragging.set(None);
        self.drop_at(drag, items, target);
    }
}

#[cfg(test)]
mod tests {
    use super::super::places_of;
    use super::*;

    fn children(id: &str) -> Vec<String> {
        let ids: &[&str] = match id {
            "root" => &["a", "b", "c"],
            "a" => &["a1", "a2"],
            "a2" => &["x", "y"],
            _ => &[],
        };
        ids.iter().map(ToString::to_string).collect()
    }

    /// Lignes visibles : a, a1, a2, x, y, b, c.
    fn with_map(dragged: &[&str], can_reorder: bool, test: impl Fn(&Map)) {
        let own = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
        let (expanded, dragged) = (own(&["a", "a2"]), own(dragged));
        let places = places_of("root", &expanded, &children);
        test(&Map {
            root: "root",
            places: &places,
            expanded: &expanded,
            children: &children,
            dragged: &dragged,
            accepts: &|target| ["root", "a", "a2", "c"].contains(&target.parent.as_str()),
            can_reorder,
            reorder_area: 0.3,
            indent: 20.0,
        });
    }

    /// Parent, puis rang actuel, rang d'insertion, ligne et niveau du trait.
    fn show(target: &TreeDropTarget) -> String {
        match target.slot {
            Some(TreeDropSlot { child_index, insertion_index, line, level }) => {
                format!("{} {child_index} {insertion_index} {line} {level}", target.parent)
            }
            None => target.parent.clone(),
        }
    }

    #[test]
    fn the_pointer_chooses_beside_or_inside() {
        with_map(&["b"], true, |map| {
            let aim = |id: &str, down: f64, across: f64| show(&map.aim(id, &|_| Pointer { down, across }, true));
            assert_eq!(aim("c", 0.1, 50.0), "root 2 1 6 0", "b, retiré, libère une place");
            assert_eq!(aim("c", 0.5, 50.0), "c");
            assert_eq!(aim("c", 0.9, 50.0), "root 3 2 7 0");
            assert_eq!(aim("a", 0.9, 50.0), "a", "un élément déplié n'a pas de place après lui");
            assert_eq!(aim("a1", 0.4, 50.0), "a 0 0 1 1");
            assert_eq!(aim("a1", 0.6, 50.0), "a 1 1 2 1", "a1 n'accepte rien : sa moitié basse est après lui");
            assert_eq!(aim("y", 0.9, 90.0), "a2 2 2 5 2");
            assert_eq!(aim("y", 0.9, 25.0), "a 2 2 5 1", "vers la gauche, on sort du groupe");
            assert_eq!(aim("y", 0.9, 5.0), "root 1 1 5 0");
            assert_eq!(aim("y", 0.2, 5.0), "a2 1 1 4 2");
        });
        with_map(&["b"], false, |map| {
            let aim = |id: &str| show(&map.aim(id, &|_| Pointer { down: 0.1, across: 5.0 }, false));
            assert_eq!((aim("c"), aim("x"), aim("b")), ("c".into(), "a2".into(), "b".into()));
        });
    }

    #[test]
    fn an_item_never_enters_itself() {
        with_map(&["a"], true, |map| {
            for (parent, allowed) in [("a", false), ("a2", false), ("c", true), ("root", true), ("b", false)] {
                assert_eq!(map.can_drop(&TreeDropTarget::on(parent)), allowed, "{parent}");
            }
        });
    }

    #[test]
    fn arrows_visit_every_allowed_place() {
        with_map(&["b"], true, |map| {
            let walk = |from: TreeDropTarget, up: bool| {
                let mut seen = Vec::new();
                let mut at = from;
                while let Some(next) = map.next(&at, up) {
                    seen.push(show(&next));
                    at = next;
                }
                (seen, at)
            };
            let (down, last) = walk(TreeDropTarget::on("y"), false);
            assert_eq!(down, ["a2 2 2 5 2", "a 2 2 5 1", "root 1 1 5 0", "root 2 1 6 0", "c", "root 3 2 7 0"]);
            let (up, _) = walk(last, true);
            assert_eq!(up[..4], ["c", "root 2 1 6 0", "root 1 1 5 0", "a 2 2 5 1"]);
            assert_eq!(up.last().map(String::as_str), Some("root 0 0 0 0"));
        });
    }
}
