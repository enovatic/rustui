//! État du Gantt : ce qui est affiché, les gestes en cours et les commandes données par le programme.

use super::gesture::Gestures;
use super::labels::{GanttLabels, GanttTitleContext};
use super::layout::GanttRow;
use super::model::{
    GanttBarLabel, GanttCenter, GanttLines, GanttOverlap, GanttReorder, GanttResource, GanttRowAlign, GanttScale,
    GanttScheduleMode, GanttSegment, GanttVariance,
};
use super::options::{GanttActivation, GanttColumn, GanttMetrics, GanttTreePanel, GanttZoom};
use crate::behavior::Controlled;
use crate::components::{ButtonSize, ButtonVariant};
use crate::date::{Date, DateLocale, Moment, TimeZone};
use crate::overlay::dom::{Slot, query_all};
use crate::schedule::{
    MomentRange, Occurrence, OccurrencesOf, OffDays, ProposedUpdate, ScheduleEvent, ScheduleInteractions,
    ScheduleSelection, ScheduleSlot, UpdateDecision, UpdateSource, occurrences_in,
};
use leptos::prelude::*;
use leptos::web_sys::{HtmlElement, MouseEvent};
use std::cmp::Ordering;
use std::sync::Arc;

/// Période affichée, transmise à chaque changement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GanttRange {
    /// Tout ce qui est affiché, y compris ce que le défilement a ajouté.
    pub visible: MomentRange,
    /// Période de l'échelle autour de `date`.
    pub active: MomentRange,
    pub scale: GanttScale,
    pub date: Moment,
}

/// Geste en cours sur une barre.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttDrag {
    pub occurrence: Occurrence,
    /// `Drag`, `ResizeStart` ou `ResizeEnd`.
    pub source: UpdateSource,
    /// Horaires proposés, alignés sur la grille.
    pub start: Moment,
    pub end: Moment,
    pub valid: bool,
}

/// Ce que reçoit le contenu personnalisé d'une barre.
#[derive(Clone, Copy)]
pub struct GanttBarState {
    pub segment: Signal<GanttSegment>,
    pub is_dragging: Signal<bool>,
    pub is_selected: Signal<bool>,
}

/// Période prévue, pour la dessiner soi-même.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttBaseline {
    pub event: Arc<ScheduleEvent>,
    pub plan: MomentRange,
    pub variance: GanttVariance,
}

/// Période prévue d'une ligne, pour la dessiner soi-même.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttRowBaseline {
    pub resource: Arc<GanttResource>,
    pub plan: MomentRange,
    /// Vide si la ligne n'a aucun évènement à comparer.
    pub variance: Option<GanttVariance>,
}

/// Synthèse d'une ligne repliable, pour la dessiner soi-même.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttSummary {
    pub resource: Arc<GanttResource>,
    pub range: MomentRange,
    /// De 0 à 100.
    pub progress: Option<f64>,
}

/// Contenus fournis par l'appelant.
#[derive(Clone, Copy)]
pub(super) struct Renders {
    pub event: Option<Callback<GanttBarState, AnyView>>,
    pub event_menu: Option<Callback<Occurrence, AnyView>>,
    pub resource_label: Option<Callback<GanttRow, AnyView>>,
    pub resource_menu: Option<Callback<GanttRow, AnyView>>,
    pub no_resources: StoredValue<Option<ViewFn>>,
    pub columns_menu: StoredValue<Option<ViewFn>>,
    pub drag_preview: Option<Callback<GanttDrag, AnyView>>,
    pub resize_indicator: Option<Callback<GanttDrag, AnyView>>,
    pub schedule_hint: Option<Callback<ScheduleSlot, AnyView>>,
    pub summary: Option<Callback<GanttSummary, AnyView>>,
    pub baseline: Option<Callback<GanttBaseline, AnyView>>,
    pub row_baseline: Option<Callback<GanttRowBaseline, AnyView>>,
}

/// Réactions de l'appelant.
#[derive(Clone, Copy)]
pub(super) struct Handlers {
    pub event_click: Option<Callback<(Occurrence, MouseEvent)>>,
    pub event_double_click: Option<Callback<(Occurrence, MouseEvent)>>,
    pub event_update: Option<Callback<ProposedUpdate, UpdateDecision>>,
    pub can_drop_event: Option<Callback<ProposedUpdate, bool>>,
    pub slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    pub select_slot: Option<Callback<ScheduleSlot>>,
    pub can_select_slot: Option<Callback<ScheduleSlot, bool>>,
    pub create_task: Option<Callback<usize>>,
    pub resource_click: Option<Callback<(GanttRow, MouseEvent)>>,
    pub resource_double_click: Option<Callback<(GanttRow, MouseEvent)>>,
    pub resource_reorder: Option<Callback<GanttReorder>>,
    pub can_reorder_resource: Option<Callback<GanttReorder, bool>>,
    pub reorder_reject: Option<Callback<GanttReorder>>,
    pub tree_width_change: Option<Callback<f64>>,
    pub summary_progress: Option<Callback<(GanttResource, Vec<Arc<ScheduleEvent>>), Option<f64>>>,
    pub occurrences_of: Option<OccurrencesOf>,
    pub event_order: Option<Callback<(Occurrence, Occurrence), Ordering>>,
    pub range_change: Option<Callback<GanttRange>>,
}

/// Réglages de l'affichage.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub now_indicator: Signal<bool>,
    pub interval: Signal<i64>,
    pub native_scroll: Signal<bool>,
    pub schedule_hint: Signal<bool>,
    pub initial_center: Signal<GanttCenter>,
    pub drag_create: Signal<bool>,
    pub create_task_hint: Signal<bool>,
    pub zoom_control: Signal<bool>,
    pub wheel_zoom: Signal<bool>,
    pub nav_variant: Signal<ButtonVariant>,
    pub nav_size: Signal<ButtonSize>,
    pub off_days: Signal<OffDays>,
    pub columns: Signal<Vec<GanttColumn>>,
    pub tree_panel: Signal<GanttTreePanel>,
    pub lines: Signal<GanttLines>,
    pub bar_label: Signal<GanttBarLabel>,
    pub offscreen_indicators: Signal<bool>,
    pub infinite_scroll: Signal<bool>,
    pub zoom_range: Signal<GanttZoom>,
    pub metrics: Signal<GanttMetrics>,
    pub sticky_nav: Signal<bool>,
    pub row_checkboxes: Signal<bool>,
    pub parent_scheduling: Signal<bool>,
    pub summary_bars: Signal<bool>,
    pub baseline_bars: Signal<bool>,
    pub dependency_lines: Signal<bool>,
    pub schedule_mode: Signal<GanttScheduleMode>,
    pub row_align: Signal<GanttRowAlign>,
    pub event_class: MaybeProp<String>,
    pub baseline_class: MaybeProp<String>,
    pub dependency_class: MaybeProp<String>,
}

/// Réglages du calendrier et des gestes.
#[derive(Clone, Copy)]
pub(super) struct Rules {
    pub zone: Signal<TimeZone>,
    pub locale: Signal<&'static DateLocale>,
    pub week_start: Signal<u32>,
    pub slot: Signal<i64>,
    pub snap: Signal<i64>,
    pub labels: Signal<GanttLabels>,
    pub min: MaybeProp<Moment>,
    pub max: MaybeProp<Moment>,
    pub activation: Signal<GanttActivation>,
    pub max_window: Signal<usize>,
    pub resources: Signal<Vec<GanttResource>>,
    pub overlap: Signal<GanttOverlap>,
    pub enforce_can_drop: Signal<bool>,
    pub can_create_task: Signal<bool>,
    pub loading: Signal<bool>,
}

/// Éléments de la page que les gestes et le défilement mesurent.
#[derive(Clone, Copy)]
pub(super) struct Parts {
    pub root: Slot,
    /// Arbre et axe, côte à côte.
    pub body: Slot,
    pub tree_pane: Slot,
    pub tree_rows: Slot,
    pub timeline_pane: Slot,
    pub axis: Slot,
    /// Contenu fourni par l'appelant pour suivre un geste.
    pub preview: Slot,
}

impl Parts {
    fn new() -> Self {
        Self {
            root: Slot::new(),
            body: Slot::new(),
            tree_pane: Slot::new(),
            tree_rows: Slot::new(),
            timeline_pane: Slot::new(),
            axis: Slot::new(),
            preview: Slot::new(),
        }
    }

    pub fn tree_viewport(self) -> Option<HtmlElement> {
        viewport_of(&self.tree_pane.peek()?)
    }

    pub fn timeline_viewport(self) -> Option<HtmlElement> {
        viewport_of(&self.timeline_pane.peek()?)
    }
}

/// Partie défilante d'un panneau.
fn viewport_of(pane: &HtmlElement) -> Option<HtmlElement> {
    query_all(pane, "[data-slot=scroll-area-viewport]").into_iter().next()
}

/// Tout l'état d'un Gantt, partagé avec les éléments qu'il contient.
#[derive(Clone, Copy)]
pub(super) struct Board {
    pub look: Look,
    pub rules: Rules,
    pub on: Handlers,
    pub render: Renders,
    pub scale: Controlled<GanttScale>,
    pub date: Controlled<Moment>,
    pub stored_events: Controlled<Vec<ScheduleEvent>>,
    pub selection: Controlled<ScheduleSelection>,
    pub interactions: Controlled<ScheduleInteractions>,
    pub collapsed: Controlled<Vec<String>>,
    pub selected_rows: Controlled<Vec<String>>,
    pub zoom: Controlled<f64>,
    /// Périodes ajoutées avant et après par le défilement.
    pub window: RwSignal<(usize, usize)>,
    /// Instant au centre de l'écran.
    pub center: RwSignal<Option<Moment>>,
    /// La date vient de glisser sous l'effet du défilement, pas d'une navigation.
    pub slid: StoredValue<bool>,
    /// L'utilisateur ou le programme a choisi la date.
    pub navigated: StoredValue<bool>,
    pub drag: RwSignal<Option<GanttDrag>>,
    pub draft: RwSignal<Option<ScheduleSlot>>,
    pub news: RwSignal<String>,
    pub now: Signal<Moment>,
    pub fixed_now: Option<Moment>,
    pub today: Memo<Date>,
    /// Période affichée, puis période de l'échelle.
    pub range: Memo<(MomentRange, MomentRange)>,
    pub events: Memo<Vec<Arc<ScheduleEvent>>>,
    pub occurrences: Memo<Vec<Occurrence>>,
    pub parts: Parts,
    pub gestures: Gestures,
}

/// De quoi construire l'état.
pub(super) struct BoardSetup {
    pub look: Look,
    pub rules: Rules,
    pub on: Handlers,
    pub render: Renders,
    pub scale: Controlled<GanttScale>,
    pub date: Controlled<Moment>,
    pub stored_events: Controlled<Vec<ScheduleEvent>>,
    pub selection: Controlled<ScheduleSelection>,
    pub interactions: Controlled<ScheduleInteractions>,
    pub collapsed: Controlled<Vec<String>>,
    pub selected_rows: Controlled<Vec<String>>,
    pub zoom: Controlled<f64>,
    pub now: Signal<Moment>,
}

impl Board {
    pub fn new(setup: BoardSetup) -> Self {
        let BoardSetup { rules, on, scale, date, stored_events, now, .. } = setup;
        let Rules { zone, week_start, .. } = rules;
        let window = RwSignal::new((0, 0));
        let range = Memo::new(move |_| {
            let (scale, date, zone, week) = (scale.get(), date.get(), zone.get(), week_start.get());
            let (visible, active) = scale.ranges(date, zone, week);
            let (before, after) = window.get();
            // Pas à pas : d'un 31, deux mois plus tôt ne donnent pas toujours la même date qu'un mois puis un autre.
            let far = |periods: usize, step: i32| {
                let at = (0..periods).fold(date, |at, _| scale.step(at, step, zone));
                scale.ranges(at, zone, week).0
            };
            let visible = match (before, after) {
                (0, 0) => visible,
                _ => MomentRange::new(far(before, -1).start, far(after, 1).end),
            };
            (visible, active)
        });
        let events =
            Memo::new(move |_| stored_events.get().into_iter().map(Arc::new).collect::<Vec<Arc<ScheduleEvent>>>());
        let board = Self {
            look: setup.look,
            rules,
            on,
            render: setup.render,
            scale,
            date,
            stored_events,
            selection: setup.selection,
            interactions: setup.interactions,
            collapsed: setup.collapsed,
            selected_rows: setup.selected_rows,
            zoom: setup.zoom,
            window,
            center: RwSignal::new(None),
            slid: StoredValue::new(false),
            navigated: StoredValue::new(false),
            drag: RwSignal::new(None),
            draft: RwSignal::new(None),
            news: RwSignal::new(String::new()),
            now,
            fixed_now: crate::date::fixed_now(),
            today: Memo::new(move |_| zone.get().date(now.get())),
            range,
            events,
            occurrences: Memo::new(move |_| {
                let range = range.get().0;
                events.with(|events| expand(events, range, zone.get(), on))
            }),
            parts: Parts::new(),
            gestures: Gestures::new(),
        };
        board.watch();
        board
    }

    /// Repart de la seule période de l'échelle quand l'appelant change la date ou l'échelle, et annonce la période.
    fn watch(self) {
        let Self { scale, date, range, rules, on, .. } = self;
        Effect::new(move |before: Option<(GanttScale, Moment)>| {
            let now = (scale.get(), date.get());
            let driven = scale.is_controlled() || date.is_controlled();
            if driven && before.is_some_and(|before| before != now) && !self.slid.get_value() {
                self.window.set((0, 0));
            }
            now
        });
        Effect::new(move |before: Option<(GanttScale, MomentRange, TimeZone)>| {
            let (visible, active) = range.get();
            let now = (scale.get(), visible, rules.zone.get());
            if let Some(changed) = on.range_change.filter(|_| before != Some(now)) {
                changed.run(GanttRange { visible, active, scale: now.0, date: date.get_untracked() });
            }
            now
        });
    }

    /// Instant présent, lu à l'horloge.
    pub fn clock(self) -> Moment {
        self.fixed_now.unwrap_or_else(Moment::now)
    }

    fn bounded(self, date: Moment) -> Moment {
        let Rules { min, max, .. } = self.rules;
        let date = min.get_untracked().map_or(date, |min| date.max(min));
        max.get_untracked().map_or(date, |max| date.min(max))
    }

    fn rewind(self) {
        self.window.set((0, 0));
        self.center.set(None);
        self.slid.set_value(false);
    }

    pub fn go_to(self, date: Moment) {
        let date = self.bounded(date);
        self.navigated.set_value(true);
        if date != self.date.get_untracked() {
            self.rewind();
            self.date.set(date);
        }
    }

    pub fn step(self, periods: i32) {
        let zone = self.rules.zone.get_untracked();
        self.go_to(self.scale.get_untracked().step(self.date.get_untracked(), periods, zone));
    }

    pub fn set_scale(self, scale: GanttScale) {
        if scale != self.scale.get_untracked() {
            self.rewind();
            self.scale.set(scale);
        }
    }

    /// Ajoute une période avant ou après. Au-delà de la limite, c'est la date qui glisse d'une période.
    pub fn extend(self, before: bool) -> bool {
        let Rules { min, max, max_window, zone, .. } = self.rules;
        let (visible, _) = self.range.get_untracked();
        let at_limit = if before {
            min.get_untracked().is_some_and(|min| visible.start <= min)
        } else {
            max.get_untracked().is_some_and(|max| visible.end >= max)
        };
        if at_limit {
            return false;
        }
        let most = max_window.get_untracked().max(1);
        let (earlier, later) = self.window.get_untracked();
        if before && earlier < most {
            self.window.set((earlier + 1, later));
        } else if !before && later < most {
            self.window.set((earlier, later + 1));
        } else {
            let step = if before { -1 } else { 1 };
            let next = self.scale.get_untracked().step(self.date.get_untracked(), step, zone.get_untracked());
            self.slid.set_value(!self.date.is_controlled());
            self.date.set(next);
            return !self.date.is_controlled();
        }
        true
    }

    pub fn zoomed(self) -> f64 {
        let GanttZoom { min, max, .. } = self.look.zoom_range.get();
        self.zoom.get().max(min).min(max)
    }

    pub fn set_zoom(self, zoom: f64) {
        let GanttZoom { min, max, .. } = self.look.zoom_range.get_untracked();
        self.zoom.set(zoom.max(min).min(max));
    }

    /// Un geste est en cours, sur une barre ou sur un créneau.
    pub fn is_busy(self) -> bool {
        self.drag.with(Option::is_some) || self.draft.with(Option::is_some)
    }

    pub fn event_time(self, range: MomentRange, all_day: bool) -> String {
        let (zone, labels) = (self.rules.zone.get(), self.rules.labels.get());
        (labels.event_range)(&labels, zone.wall(range.start), zone.wall(range.end), all_day, self.rules.locale.get())
    }

    /// Titre de la période que l'on regarde.
    pub fn title(self) -> String {
        let Rules { zone, locale, week_start, labels, .. } = self.rules;
        let (scale, zone) = (self.scale.get(), zone.get());
        let at = self.center.get().unwrap_or_else(|| self.date.get());
        let (_, range) = scale.ranges(at, zone, week_start.get());
        let labels = labels.get();
        let at = zone.wall(at);
        (labels.title)(&labels, GanttTitleContext { scale, at, range, zone, locale: locale.get() })
    }

    pub fn can_select(self, slot: &ScheduleSlot) -> bool {
        self.on.can_select_slot.is_none_or(|can| can.run(slot.clone()))
    }

    pub fn select_event(self, key: &str, additive: bool) {
        let mut selection = self.selection.get_untracked();
        match selection.keys.iter().position(|known| known == key) {
            Some(at) if additive => {
                selection.keys.remove(at);
            }
            _ if additive => selection.keys.push(key.to_string()),
            _ => selection.keys = vec![key.to_string()],
        }
        self.selection.set(selection);
    }

    /// Soumet de nouveaux horaires à l'appelant, puis les applique avec les autres changements de `event`.
    pub fn propose(self, update: ProposedUpdate) -> bool {
        let decision = self.on.event_update.map_or(UpdateDecision::Accept, |ask| ask.run(update.clone()));
        let ProposedUpdate { event, start, end, all_day, resource_id, .. } = update;
        let (start, end, all_day) = match decision {
            UpdateDecision::Reject => return false,
            UpdateDecision::Accept => (start, end, all_day),
            UpdateDecision::Adjust { start, end, all_day } => (start, end, all_day),
        };
        let mut events = self.stored_events.get_untracked();
        if let Some(own) = events.iter_mut().find(|own| own.id == event.id) {
            *own = ScheduleEvent { start, end, all_day, resource_id, ..ScheduleEvent::clone(&event) };
        }
        self.stored_events.set(events);
        true
    }
}

fn expand(events: &[Arc<ScheduleEvent>], range: MomentRange, zone: TimeZone, on: Handlers) -> Vec<Occurrence> {
    let mut found = occurrences_in(events, range, zone, on.occurrences_of);
    match on.event_order {
        Some(order) => found.sort_by(|a, b| order.run((a.clone(), b.clone()))),
        None => found.sort_by_key(|one| std::cmp::Reverse(one.event.priority)),
    }
    found
}

// ------------------------------------------------------------------ commandes

/// Commandes d'un [`Gantt`](super::Gantt) : à créer avec [`GanttApi::new`] et à lui donner par la prop `api`, ou à
/// obtenir avec [`use_gantt`] depuis son contenu.
///
/// Les lectures sont réactives. Tant que le Gantt n'est pas affiché, elles sont vides et les commandes sans effet.
#[derive(Clone, Copy)]
pub struct GanttApi(RwSignal<Option<Board>>);

impl Default for GanttApi {
    fn default() -> Self {
        Self::new()
    }
}

/// Commandes du Gantt qui contient l'appelant.
pub fn use_gantt() -> GanttApi {
    expect_context::<GanttApi>()
}

impl GanttApi {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }

    pub(super) fn bind(self, board: Board) {
        self.0.set(Some(board));
        on_cleanup(move || {
            self.0.try_set(None);
        });
    }

    fn board(self) -> Option<Board> {
        self.0.try_get_untracked().flatten()
    }

    fn read<T: Default>(self, read: impl FnOnce(Board) -> T) -> T {
        self.0.get().map(read).unwrap_or_default()
    }

    // -------------------------------------------------------------- navigation

    pub fn next(self) {
        self.step(1);
    }

    pub fn previous(self) {
        self.step(-1);
    }

    /// Avance d'autant de périodes, ou recule si le nombre est négatif.
    pub fn step(self, periods: i32) {
        if let Some(board) = self.board() {
            board.step(periods);
        }
    }

    pub fn today(self) {
        if let Some(board) = self.board() {
            board.go_to(board.clock());
        }
    }

    pub fn go_to(self, date: Moment) {
        if let Some(board) = self.board() {
            board.go_to(date);
        }
    }

    pub fn set_scale(self, scale: GanttScale) {
        if let Some(board) = self.board() {
            board.set_scale(scale);
        }
    }

    pub fn set_zoom(self, zoom: f64) {
        if let Some(board) = self.board() {
            board.set_zoom(zoom);
        }
    }

    pub fn scale(self) -> GanttScale {
        self.read(|board| board.scale.get())
    }

    pub fn date(self) -> Option<Moment> {
        self.read(|board| Some(board.date.get()))
    }

    /// Titre de la période que l'on regarde.
    pub fn title(self) -> String {
        self.read(Board::title)
    }

    /// La période de l'échelle contient-elle le présent ?
    pub fn is_today(self) -> bool {
        self.read(|board| board.range.get().1.contains(board.now.get()))
    }

    pub fn range(self) -> Option<GanttRange> {
        self.read(|board| {
            let (visible, active) = board.range.get();
            Some(GanttRange { visible, active, scale: board.scale.get(), date: board.date.get() })
        })
    }

    // -------------------------------------------------------------- évènements

    pub fn events(self) -> Vec<ScheduleEvent> {
        self.read(|board| board.stored_events.get())
    }

    pub fn event(self, id: &str) -> Option<ScheduleEvent> {
        self.events().into_iter().find(|event| event.id == id)
    }

    pub fn set_events(self, events: Vec<ScheduleEvent>) {
        if let Some(board) = self.board() {
            board.stored_events.set(events);
        }
    }

    pub fn add_event(self, event: ScheduleEvent) {
        if let Some(board) = self.board() {
            let mut events = board.stored_events.get_untracked();
            events.push(event);
            board.stored_events.set(events);
        }
    }

    /// Modifie un évènement. Un changement d'horaire passe d'abord par `on_event_update`, qui peut le refuser.
    pub fn update_event(self, id: &str, change: impl FnOnce(&mut ScheduleEvent)) {
        let Some(board) = self.board() else { return };
        let mut events = board.stored_events.get_untracked();
        let Some(event) = events.iter_mut().find(|event| event.id == id) else { return };
        let times = |event: &ScheduleEvent| (event.start, event.end, event.all_day);
        let before = times(event);
        change(event);
        if times(event) == before {
            board.stored_events.set(events);
            return;
        }
        let event = Arc::new(event.clone());
        board.propose(ProposedUpdate {
            occurrence: None,
            start: event.start,
            end: event.end,
            all_day: event.all_day,
            resource_id: event.resource_id.clone(),
            source: UpdateSource::Api,
            event,
        });
    }

    pub fn remove_event(self, id: &str) {
        if let Some(board) = self.board() {
            let mut events = board.stored_events.get_untracked();
            events.retain(|event| event.id != id);
            board.stored_events.set(events);
        }
    }

    /// Occurrences de la période affichée.
    pub fn occurrences(self) -> Vec<Occurrence> {
        self.read(|board| board.occurrences.get())
    }

    /// Occurrences d'une période, même hors de l'écran.
    pub fn occurrences_in(self, range: MomentRange) -> Vec<Occurrence> {
        self.read(|board| board.events.with(|events| expand(events, range, board.rules.zone.get(), board.on)))
    }

    /// Occurrences qui chevauchent une période, sans celles de l'évènement `except`.
    pub fn overlapping(self, range: MomentRange, except: Option<&str>) -> Vec<Occurrence> {
        let mut found = self.occurrences_in(range);
        found.retain(|one| Some(one.event.id.as_str()) != except);
        found
    }

    // -------------------------------------------------------------- sélection et gestes

    pub fn selection(self) -> ScheduleSelection {
        self.read(|board| board.selection.get())
    }

    pub fn select(self, selection: ScheduleSelection) {
        if let Some(board) = self.board() {
            board.selection.set(selection);
        }
    }

    /// Sélectionne l'occurrence qui a cette clé. Avec `additive`, l'ajoute aux autres ou l'en retire.
    pub fn select_event(self, key: &str, additive: bool) {
        if let Some(board) = self.board() {
            board.select_event(key, additive);
        }
    }

    pub fn clear_selection(self) {
        self.select(ScheduleSelection::default());
    }

    pub fn interactions(self) -> ScheduleInteractions {
        self.read(|board| board.interactions.get())
    }

    pub fn set_interactions(self, interactions: ScheduleInteractions) {
        if let Some(board) = self.board() {
            board.interactions.set(interactions);
        }
    }
}
