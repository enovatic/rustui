//! État du calendrier d'évènements : ce qui est affiché, les gestes en cours et les commandes données par le programme.

use super::gesture::Gestures;
use super::labels::{EventCalendarLabels, EventCalendarTitleContext};
use super::model::{
    CalendarView, DaySpan, EventCalendarDay, EventCalendarResource, EventCalendarSegment, Index, ViewRules,
};
use super::options::{
    EventCalendarActivation, EventCalendarClasses, EventCalendarNavTooltips, EventCalendarTooltip,
    EventCalendarViewSettings,
};
use crate::behavior::Controlled;
use crate::components::{ButtonSize, ButtonVariant};
use crate::date::{Date, DateLocale, Moment, TimeZone};
use crate::overlay::Align;
use crate::overlay::dom::Slot;
use crate::schedule::{
    MomentRange, Occurrence, OccurrencesOf, OffDays, ProposedUpdate, ScheduleEvent, ScheduleInteractions,
    ScheduleSelection, ScheduleSlot, UpdateDecision, UpdateSource, occurrences_in,
};
use leptos::prelude::*;
use leptos::web_sys::{HtmlElement, MouseEvent};
use send_wrapper::SendWrapper;
use std::cmp::{Ordering, Reverse};
use std::sync::Arc;

/// Période affichée, transmise à chaque changement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventCalendarRange {
    /// Tous les jours affichés, y compris ceux des mois voisins : c'est la période à charger.
    pub visible: MomentRange,
    /// Mois, semaine ou jours de la vue.
    pub active: MomentRange,
    pub view: CalendarView,
    pub date: Moment,
}

/// Geste en cours sur un évènement.
#[derive(Clone, Debug, PartialEq)]
pub struct EventCalendarDrag {
    pub occurrence: Occurrence,
    /// `Drag`, `ResizeStart` ou `ResizeEnd`.
    pub source: UpdateSource,
    /// Horaires proposés, alignés sur la grille.
    pub start: Moment,
    pub end: Moment,
    pub all_day: bool,
    /// La place visée est un jour, pas une heure.
    pub by_day: bool,
    /// Ressource visée, dans la vue des ressources.
    pub resource_id: Option<String>,
    pub valid: bool,
}

impl EventCalendarDrag {
    pub(super) fn is_move(&self) -> bool {
        self.source == UpdateSource::Drag
    }

    pub(super) fn range(&self) -> MomentRange {
        MomentRange::new(self.start, self.end)
    }
}

/// Raison pour laquelle un évènement ne peut pas être déplacé ou étiré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventCalendarBlockReason {
    ReadOnly,
    /// `draggable` ou `resizable` est faux sur l'évènement.
    Disabled,
    /// Le geste est coupé pour tout le calendrier.
    InteractionsOff,
}

/// Tentative de geste sur un évènement qui ne le permet pas.
#[derive(Clone, Debug, PartialEq)]
pub struct EventCalendarBlocked {
    pub occurrence: Occurrence,
    /// Vrai pour un bord tiré, faux pour un déplacement.
    pub is_resize: bool,
    pub reason: EventCalendarBlockReason,
}

/// Ce que reçoit le contenu personnalisé d'un évènement.
#[derive(Clone, Copy)]
pub struct EventCalendarEventState {
    pub segment: Signal<EventCalendarSegment>,
    pub view: CalendarView,
    pub is_dragging: Signal<bool>,
    pub is_selected: Signal<bool>,
}

/// Jour d'un en-tête, pour l'écrire soi-même.
#[derive(Clone, Copy)]
pub struct EventCalendarDayHeader {
    pub day: Date,
    pub view: CalendarView,
    pub is_today: Signal<bool>,
}

/// Case du mois, pour la dessiner soi-même.
#[derive(Clone)]
pub struct EventCalendarMonthCell {
    pub day: Date,
    pub segments: Signal<EventCalendarDay>,
    pub is_today: Signal<bool>,
    /// Le jour appartient à un mois voisin.
    pub is_outside: Signal<bool>,
    /// Nombre d'évènements qui n'ont pas la place de s'afficher.
    pub overflow: Signal<usize>,
    /// Contenu habituel de la case.
    pub default_content: ViewFn,
}

/// Fond d'une colonne de jour, pour le dessiner soi-même. Une minute mesure `calc(var(--ec-hour-height) / 60)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventCalendarDayBounds {
    pub day: Date,
    /// Première et dernière minutes affichées.
    pub start: i64,
    pub end: i64,
    /// Durée du jour : 1440, ou 1380 et 1500 quand l'heure change.
    pub total: i64,
}

/// Évènements d'un jour qui n'ont pas la place de s'afficher.
#[derive(Clone, Debug, PartialEq)]
pub struct EventCalendarMore {
    pub day: Date,
    pub count: usize,
    pub segments: Vec<EventCalendarSegment>,
}

/// Contenus fournis par l'appelant.
#[derive(Clone, Copy)]
pub(super) struct Renders {
    pub event: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    pub agenda_event: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    pub event_tooltip: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    pub month_cell: Option<Callback<EventCalendarMonthCell, AnyView>>,
    pub day_background: Option<Callback<EventCalendarDayBounds, AnyView>>,
    pub day_header: Option<Callback<EventCalendarDayHeader, AnyView>>,
    pub time_gutter_slot: Option<Callback<Moment, Option<AnyView>>>,
    pub all_day_section: Option<Callback<(Vec<Date>, Vec<EventCalendarSegment>), AnyView>>,
    pub more: Option<Callback<EventCalendarMore, AnyView>>,
    pub more_content: Option<Callback<(EventCalendarMore, Callback<()>), AnyView>>,
    pub now_indicator: Option<Callback<Moment, AnyView>>,
    pub no_events: StoredValue<Option<ViewFn>>,
    pub resource_header: Option<Callback<EventCalendarResource, AnyView>>,
}

/// Réactions de l'appelant.
#[derive(Clone, Copy)]
pub(super) struct Handlers {
    pub event_click: Option<Callback<(Occurrence, MouseEvent)>>,
    pub event_double_click: Option<Callback<(Occurrence, MouseEvent)>>,
    pub event_update: Option<Callback<ProposedUpdate, UpdateDecision>>,
    pub can_drop_event: Option<Callback<ProposedUpdate, bool>>,
    pub drag_blocked: Option<Callback<EventCalendarBlocked>>,
    pub slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    pub select_slot: Option<Callback<ScheduleSlot>>,
    pub can_select_slot: Option<Callback<ScheduleSlot, bool>>,
    pub more_click: Option<Callback<EventCalendarMore, bool>>,
    pub occurrences_of: Option<OccurrencesOf>,
    pub event_order: Option<Callback<(Occurrence, Occurrence), Ordering>>,
    pub range_change: Option<Callback<EventCalendarRange>>,
}

/// Réglages de l'affichage.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub scroll_to_hour: Signal<i64>,
    pub now_indicator: Signal<bool>,
    pub interval: Signal<i64>,
    pub max_events: MaybeProp<usize>,
    pub week_numbers: Signal<bool>,
    pub shortcuts: Signal<bool>,
    pub page_scroll: Signal<bool>,
    pub sticky_nav: Signal<bool>,
    pub day_class: Option<Callback<Date, Option<String>>>,
    pub today_class: MaybeProp<String>,
    pub day_add_button: Signal<bool>,
    pub native_scroll: Signal<bool>,
    pub nav_variant: Signal<ButtonVariant>,
    pub nav_size: Signal<ButtonSize>,
    pub off_days: MaybeProp<OffDays>,
    pub classes: Signal<EventCalendarClasses>,
    pub day_count_presets: Signal<Vec<i64>>,
    pub nav_tooltips: Signal<EventCalendarNavTooltips>,
    pub event_tooltip: MaybeProp<EventCalendarTooltip>,
    pub compact_minutes: Signal<i64>,
    pub more_align: Signal<Align>,
}

/// Réglages du calendrier et des gestes.
#[derive(Clone, Copy)]
pub(super) struct Rules {
    pub zone: Signal<TimeZone>,
    pub locale: Signal<&'static DateLocale>,
    pub week_start: Signal<u32>,
    pub views: Signal<Vec<CalendarView>>,
    /// Première et dernière heures affichées.
    pub hours: Signal<(i64, i64)>,
    pub slot: Signal<i64>,
    pub snap: Signal<i64>,
    pub agenda_days: Signal<i64>,
    pub fixed_weeks: Signal<bool>,
    pub outside_days: Signal<bool>,
    pub labels: Signal<EventCalendarLabels>,
    pub resources: Signal<Vec<EventCalendarResource>>,
    pub weekend_days: Signal<Vec<u32>>,
    pub activation: Signal<EventCalendarActivation>,
    pub loading: Signal<bool>,
}

impl Rules {
    fn view(self, day_count: i64) -> ViewRules {
        ViewRules {
            zone: self.zone.get(),
            week_start: self.week_start.get(),
            day_count,
            agenda_days: self.agenda_days.get(),
            fixed_weeks: self.fixed_weeks.get(),
        }
    }
}

/// Évènement qui a le focus, pour le lui rendre quand un déplacement recrée son élément.
pub(super) struct Focused {
    pub el: HtmlElement,
    pub event: String,
    pub index: Option<usize>,
}

/// Ce qui change pendant l'usage, donné par les props ou gardé par le calendrier.
#[derive(Clone, Copy)]
pub(super) struct State {
    pub view: Controlled<CalendarView>,
    pub date: Controlled<Moment>,
    pub day_count: Controlled<i64>,
    pub events: Controlled<Vec<ScheduleEvent>>,
    pub selection: Controlled<ScheduleSelection>,
    pub interactions: Controlled<ScheduleInteractions>,
    pub view_settings: Controlled<EventCalendarViewSettings>,
}

/// Tout l'état d'un calendrier, partagé avec les éléments qu'il contient.
#[derive(Clone, Copy)]
pub(super) struct Board {
    pub look: Look,
    pub rules: Rules,
    pub on: Handlers,
    pub render: Renders,
    pub state: State,
    /// Vue affichée : celle qui est demandée, si elle est proposée.
    pub view: Memo<CalendarView>,
    /// L'utilisateur ou le programme a choisi la date.
    pub navigated: StoredValue<bool>,
    pub drag: RwSignal<Option<EventCalendarDrag>>,
    pub draft: RwSignal<Option<ScheduleSlot>>,
    pub news: RwSignal<String>,
    pub now: Signal<Moment>,
    pub fixed_now: Option<Moment>,
    pub today: Memo<Date>,
    /// Jours affichés, puis jours de la période.
    pub days: Memo<(DaySpan, DaySpan)>,
    pub index: Memo<Arc<Index>>,
    pub root: Slot,
    /// Fait défiler la grille jusqu'à une minute du jour.
    pub scroller: StoredValue<Option<Callback<i64>>>,
    pub focused: StoredValue<Option<SendWrapper<Focused>>>,
    pub gestures: Gestures,
}

impl Board {
    pub fn new(look: Look, rules: Rules, on: Handlers, render: Renders, state: State, now: Signal<Moment>) -> Self {
        let view =
            Memo::new(move |_| {
                let wanted = state.view.get();
                rules.views.with(|views| {
                    if views.contains(&wanted) { wanted } else { views.first().copied().unwrap_or_default() }
                })
            });
        let days = Memo::new(move |_| {
            let rules = rules.view(state.day_count.get().max(1));
            view.get().days(rules.zone.date(state.date.get()), rules)
        });
        let events = Memo::new(move |_| state.events.get().into_iter().map(Arc::new).collect::<Vec<_>>());
        let index = Memo::new(move |_| {
            let (zone, shown) = (rules.zone.get(), days.get().0);
            let found = events.with(|events| expand(events, shown.moments(zone), zone, on));
            Arc::new(Index::new(found, shown, zone, rules.week_start.get()))
        });
        let board = Self {
            look,
            rules,
            on,
            render,
            state,
            view,
            navigated: StoredValue::new(false),
            drag: RwSignal::new(None),
            draft: RwSignal::new(None),
            news: RwSignal::new(String::new()),
            now,
            fixed_now: crate::date::fixed_now(),
            today: Memo::new(move |_| rules.zone.get().date(now.get())),
            days,
            index,
            root: Slot::new(),
            scroller: StoredValue::new(None),
            focused: StoredValue::new(None),
            gestures: Gestures::new(),
        };
        Effect::new(move |before: Option<(CalendarView, MomentRange)>| {
            let range = board.range();
            let now = (range.view, range.visible);
            if let Some(changed) = on.range_change.filter(|_| before != Some(now)) {
                untrack(|| changed.run(range));
            }
            now
        });
        board
    }

    pub fn range(self) -> EventCalendarRange {
        let ((visible, active), zone) = (self.days.get(), self.rules.zone.get());
        EventCalendarRange {
            visible: visible.moments(zone),
            active: active.moments(zone),
            view: self.view.get(),
            date: self.state.date.get(),
        }
    }

    /// Instant présent, lu à l'horloge.
    pub fn clock(self) -> Moment {
        self.fixed_now.unwrap_or_else(Moment::now)
    }

    /// La période contient-elle le présent ?
    pub fn is_current(self) -> bool {
        self.days.get().1.contains(self.today.get())
    }

    pub fn go_to(self, date: Moment) {
        self.navigated.set_value(true);
        self.state.date.set(date);
    }

    pub fn step(self, periods: i32) {
        let rules = untrack(|| self.rules.view(self.state.day_count.get().max(1)));
        self.go_to(self.view.get_untracked().step(self.state.date.get_untracked(), periods, rules));
    }

    pub fn set_view(self, view: CalendarView, day_count: Option<i64>) {
        if let Some(count) = day_count {
            self.state.day_count.set(count.max(1));
        }
        self.state.view.set(view);
    }

    /// Titre de la période affichée.
    pub fn title(self) -> String {
        let Rules { zone, locale, labels, .. } = self.rules;
        let (zone, labels) = (zone.get(), labels.get());
        let context = EventCalendarTitleContext {
            view: self.view.get(),
            at: zone.wall(self.state.date.get()),
            range: self.days.get().1.moments(zone),
            zone,
            locale: locale.get(),
        };
        (labels.title)(&labels, context)
    }

    pub fn event_time(self, range: MomentRange, all_day: bool) -> String {
        let (zone, labels) = (self.rules.zone.get(), self.rules.labels.get());
        (labels.event_range)(&labels, zone.wall(range.start), zone.wall(range.end), all_day, self.rules.locale.get())
    }

    pub fn day_range(self, range: MomentRange) -> String {
        let (zone, labels) = (self.rules.zone.get(), self.rules.labels.get());
        (labels.day_range)(&labels, zone.wall(range.start), zone.wall(range.end), self.rules.locale.get())
    }

    pub fn class(self, of: impl FnOnce(EventCalendarClasses) -> Option<&'static str>) -> &'static str {
        of(self.look.classes.get()).unwrap_or_default()
    }

    // -------------------------------------------------------------- réglages d'affichage

    pub fn shows_weekends(self) -> bool {
        self.state.view_settings.get().weekends.unwrap_or(true)
    }

    pub fn shows_week_numbers(self) -> bool {
        self.state.view_settings.get().week_numbers.unwrap_or_else(|| self.look.week_numbers.get())
    }

    pub fn shows_now(self) -> bool {
        self.state.view_settings.get().now_indicator.unwrap_or_else(|| self.look.now_indicator.get())
    }

    pub fn is_weekend(self, day: Date) -> bool {
        self.rules.weekend_days.with(|days| days.contains(&day.weekday()))
    }

    /// Classes d'un jour non travaillé, s'il en est un.
    pub fn off_class(self, day: Date) -> Option<&'static str> {
        let own = self.look.off_days.get();
        let is_off = match (self.state.view_settings.get().off_days, &own) {
            (Some(false), _) | (None, None) => false,
            (_, Some(off)) if !off.days.is_empty() => off.days.iter().any(|days| days.matches(day)),
            (Some(true), _) => self.is_weekend(day),
            (None, Some(_)) => false,
        };
        is_off.then(|| own.and_then(|off| off.class).unwrap_or("bg-muted/25"))
    }

    pub fn day_class(self, day: Date) -> String {
        self.look.day_class.and_then(|class| class.run(day)).unwrap_or_default()
    }

    // -------------------------------------------------------------- évènements

    pub fn can_select(self, slot: &ScheduleSlot) -> bool {
        self.on.can_select_slot.is_none_or(|can| can.run(slot.clone()))
    }

    pub fn select_event(self, key: &str, additive: bool) {
        let mut selection = self.state.selection.get_untracked();
        match selection.keys.iter().position(|known| known == key) {
            Some(at) if additive => {
                selection.keys.remove(at);
            }
            _ if additive => selection.keys.push(key.to_string()),
            _ => selection.keys = vec![key.to_string()],
        }
        self.state.selection.set(selection);
    }

    /// La clé d'une occurrence contient son début : la sélection suit l'évènement qu'on déplace.
    fn follow_key(self, id: &str, old: &str, start: Moment) {
        let new = format!("{id}::{}", start.to_iso());
        let mut selection = self.state.selection.get_untracked();
        if new != old
            && let Some(key) = selection.keys.iter_mut().find(|key| *key == old)
        {
            *key = new;
            self.state.selection.set(selection);
        }
    }

    /// Soumet de nouveaux horaires à l'appelant, puis les applique avec les autres changements de `event`.
    pub fn propose(self, update: ProposedUpdate) -> bool {
        let decision = self.on.event_update.map_or(UpdateDecision::Accept, |ask| ask.run(update.clone()));
        let ProposedUpdate { event, occurrence, start, end, all_day, resource_id, .. } = update;
        let (start, end, all_day) = match decision {
            UpdateDecision::Reject => return false,
            UpdateDecision::Accept => (start, end, all_day),
            UpdateDecision::Adjust { start, end, all_day } => (start, end, all_day),
        };
        let mut events = self.state.events.get_untracked();
        if let Some(own) = events.iter_mut().find(|own| own.id == event.id) {
            let key = occurrence.map_or_else(|| format!("{}::{}", own.id, own.start.to_iso()), |one| one.key);
            self.follow_key(&event.id, &key, start);
            *own = ScheduleEvent { start, end, all_day, resource_id, ..ScheduleEvent::clone(&event) };
        }
        self.state.events.set(events);
        true
    }
}

fn expand(events: &[Arc<ScheduleEvent>], range: MomentRange, zone: TimeZone, on: Handlers) -> Vec<Occurrence> {
    let mut found = occurrences_in(events, range, zone, on.occurrences_of);
    match on.event_order {
        Some(order) => found.sort_by(|a, b| order.run((a.clone(), b.clone()))),
        None => found.sort_by_key(|one| Reverse(one.event.priority)),
    }
    found
}

// ------------------------------------------------------------------ commandes

/// Commandes d'un [`EventCalendar`](super::EventCalendar) : à créer avec [`EventCalendarApi::new`] et à lui donner par la
/// prop `api`, ou à obtenir avec [`use_event_calendar`] depuis son contenu.
///
/// Les lectures sont réactives. Tant que le calendrier n'est pas affiché, elles sont vides et les commandes sans effet.
#[derive(Clone, Copy)]
pub struct EventCalendarApi(RwSignal<Option<Board>>);

impl Default for EventCalendarApi {
    fn default() -> Self {
        Self::new()
    }
}

/// Commandes du calendrier qui contient l'appelant.
pub fn use_event_calendar() -> EventCalendarApi {
    expect_context::<EventCalendarApi>()
}

impl EventCalendarApi {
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

    pub fn set_view(self, view: CalendarView) {
        if let Some(board) = self.board() {
            board.set_view(view, None);
        }
    }

    /// Affiche autant de jours à partir de la date.
    pub fn show_days(self, count: i64) {
        if let Some(board) = self.board() {
            board.set_view(CalendarView::Days, Some(count));
        }
    }

    /// Fait défiler la grille jusqu'à cette minute du jour. Sans effet sur les vues sans heures.
    pub fn scroll_to(self, minute: i64) {
        if let Some(scroll) = self.board().and_then(|board| board.scroller.get_value()) {
            scroll.run(minute);
        }
    }

    pub fn view(self) -> CalendarView {
        self.read(|board| board.view.get())
    }

    pub fn date(self) -> Option<Moment> {
        self.read(|board| Some(board.state.date.get()))
    }

    /// Titre de la période affichée.
    pub fn title(self) -> String {
        self.read(Board::title)
    }

    /// La période affichée contient-elle aujourd'hui ?
    pub fn is_today(self) -> bool {
        self.read(Board::is_current)
    }

    pub fn range(self) -> Option<EventCalendarRange> {
        self.read(|board| Some(board.range()))
    }

    pub fn view_settings(self) -> EventCalendarViewSettings {
        self.read(|board| board.state.view_settings.get())
    }

    pub fn set_view_settings(self, settings: EventCalendarViewSettings) {
        if let Some(board) = self.board() {
            board.state.view_settings.set(settings);
        }
    }

    // -------------------------------------------------------------- évènements

    pub fn events(self) -> Vec<ScheduleEvent> {
        self.read(|board| board.state.events.get())
    }

    pub fn event(self, id: &str) -> Option<ScheduleEvent> {
        self.events().into_iter().find(|event| event.id == id)
    }

    pub fn set_events(self, events: Vec<ScheduleEvent>) {
        if let Some(board) = self.board() {
            board.state.events.set(events);
        }
    }

    pub fn add_event(self, event: ScheduleEvent) {
        if let Some(board) = self.board() {
            let mut events = board.state.events.get_untracked();
            events.push(event);
            board.state.events.set(events);
        }
    }

    /// Modifie un évènement. Un changement d'horaire passe d'abord par `on_event_update`, qui peut le refuser.
    pub fn update_event(self, id: &str, change: impl FnOnce(&mut ScheduleEvent)) {
        let Some(board) = self.board() else { return };
        let mut events = board.state.events.get_untracked();
        let Some(event) = events.iter_mut().find(|event| event.id == id) else { return };
        let times = |event: &ScheduleEvent| (event.start, event.end, event.all_day);
        let before = times(event);
        change(event);
        if times(event) == before {
            board.state.events.set(events);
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
            let mut events = board.state.events.get_untracked();
            events.retain(|event| event.id != id);
            board.state.events.set(events);
        }
    }

    /// Occurrences de la période affichée.
    pub fn occurrences(self) -> Vec<Occurrence> {
        self.read(|board| board.index.get().occurrences.clone())
    }

    /// Occurrences d'une période, même hors de l'écran.
    pub fn occurrences_in(self, range: MomentRange) -> Vec<Occurrence> {
        self.read(|board| {
            let events: Vec<_> = board.state.events.get().into_iter().map(Arc::new).collect();
            expand(&events, range, board.rules.zone.get(), board.on)
        })
    }

    /// Évènements d'un jour affiché.
    pub fn day(self, day: Date) -> EventCalendarDay {
        self.read(|board| board.index.get().day(day))
    }

    /// Occurrences qui chevauchent une période, sans celles de l'évènement `except`.
    pub fn overlapping(self, range: MomentRange, except: Option<&str>) -> Vec<Occurrence> {
        let mut found = self.occurrences_in(range);
        found.retain(|one| Some(one.event.id.as_str()) != except);
        found
    }

    // -------------------------------------------------------------- sélection et gestes

    pub fn selection(self) -> ScheduleSelection {
        self.read(|board| board.state.selection.get())
    }

    pub fn select(self, selection: ScheduleSelection) {
        if let Some(board) = self.board() {
            board.state.selection.set(selection);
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
        self.read(|board| board.state.interactions.get())
    }

    pub fn set_interactions(self, interactions: ScheduleInteractions) {
        if let Some(board) = self.board() {
            board.state.interactions.set(interactions);
        }
    }
}
