//! Calendrier d'évènements : mois, semaine, jour, quelques jours, agenda et ressources (ReUI, MIT).

mod agenda;
mod chip;
mod column;
mod gesture;
mod ghost;
mod grid;
mod labels;
mod model;
mod month;
mod month_cell;
mod nav;
mod options;
mod store;

pub use agenda::EventCalendarAgendaView;
pub use chip::{EVENT_CALENDAR_COLORS, EVENT_CALENDAR_FADE_TRUNCATE, EventCalendarEvent};
pub use grid::{
    EventCalendarDayView, EventCalendarDaysView, EventCalendarResourceView, EventCalendarTimeGrid,
    EventCalendarWeekView,
};
pub use labels::{EventCalendarLabels, EventCalendarTitleContext};
pub use model::{CalendarView, EventCalendarDay, EventCalendarResource, EventCalendarSegment};
pub use month::EventCalendarMonthView;
pub use nav::{
    EventCalendarDatePicker, EventCalendarNav, EventCalendarNavNext, EventCalendarNavPrevious, EventCalendarNavToday,
    EventCalendarTitle, EventCalendarToolbar, EventCalendarViewSwitcher,
};
pub use options::{
    EventCalendarActivation, EventCalendarClasses, EventCalendarNavTooltips, EventCalendarTooltip,
    EventCalendarViewSettings,
};
pub use store::{
    EventCalendarApi, EventCalendarBlockReason, EventCalendarBlocked, EventCalendarDayBounds, EventCalendarDayHeader,
    EventCalendarDrag, EventCalendarEventState, EventCalendarMonthCell, EventCalendarMore, EventCalendarRange,
    use_event_calendar,
};

use super::{ButtonSize, ButtonVariant};
use crate::behavior::{Controlled, in_browser};
use crate::date::locale::EN_US;
use crate::date::{Date, DateLocale, Moment, TimeZone, use_now_every};
use crate::overlay::Align;
use crate::schedule::{
    Occurrence, OccurrencesOf, OffDays, ProposedUpdate, ScheduleEvent, ScheduleInteractions, ScheduleSelection,
    ScheduleSlot, UpdateDecision,
};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use std::cmp::Ordering;
use std::time::Duration;
use store::{Board, Handlers, Look, Renders, Rules, State};

/// Calendrier d'évènements. Contient en général [`EventCalendarNav`] puis [`EventCalendarContent`].
#[component]
pub fn EventCalendar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    /// Commandes, créées par l'appelant avec [`EventCalendarApi::new`].
    #[prop(optional)]
    api: Option<EventCalendarApi>,

    /// Évènements imposés. Sans cette prop, le calendrier garde les siens.
    #[prop(into, optional)]
    events: MaybeProp<Vec<ScheduleEvent>>,
    /// Évènements de départ. S'ils changent ensuite, ils remplacent ceux qui sont affichés.
    #[prop(into, optional)]
    default_events: Signal<Vec<ScheduleEvent>>,
    #[prop(into, optional)] on_events_change: Option<Callback<Vec<ScheduleEvent>>>,
    /// Vue affichée, si l'appelant la pilote.
    #[prop(into, optional)]
    view: MaybeProp<CalendarView>,
    #[prop(optional)] default_view: CalendarView,
    #[prop(into, optional)] on_view_change: Option<Callback<CalendarView>>,
    /// Vues proposées, dans l'ordre du menu. Par défaut, toutes, celle des ressources seulement s'il y en a.
    #[prop(into, optional)]
    views: MaybeProp<Vec<CalendarView>>,
    /// Date affichée, si l'appelant la pilote.
    #[prop(into, optional)]
    date: MaybeProp<Moment>,
    /// Date de départ. Par défaut, le présent.
    #[prop(into, optional)]
    default_date: MaybeProp<Moment>,
    #[prop(into, optional)] on_date_change: Option<Callback<Moment>>,
    /// Nombre de jours de la vue [`CalendarView::Days`].
    #[prop(into, optional)]
    day_count: MaybeProp<i64>,
    #[prop(default = 3)] default_day_count: i64,
    #[prop(into, optional)] on_day_count_change: Option<Callback<i64>>,
    #[prop(into, optional)] selection: MaybeProp<ScheduleSelection>,
    #[prop(optional)] default_selection: ScheduleSelection,
    #[prop(into, optional)] on_selection_change: Option<Callback<ScheduleSelection>>,
    /// Gestes permis : déplacer, redimensionner, tracer un créneau.
    #[prop(into, optional)]
    interactions: MaybeProp<ScheduleInteractions>,
    #[prop(optional)] default_interactions: ScheduleInteractions,
    #[prop(into, optional)] on_interactions_change: Option<Callback<ScheduleInteractions>>,
    /// Réglages que l'utilisateur change pendant l'usage. Ils passent avant les props du même nom.
    #[prop(into, optional)]
    view_settings: MaybeProp<EventCalendarViewSettings>,
    #[prop(optional)] default_view_settings: EventCalendarViewSettings,
    #[prop(into, optional)] on_view_settings_change: Option<Callback<EventCalendarViewSettings>>,
    /// Estompe le calendrier et le rend inerte pendant un chargement.
    #[prop(into, optional)]
    loading: Signal<bool>,
    /// Fuseau horaire d'affichage. Par défaut, celui du visiteur.
    #[prop(into, default = TimeZone::LOCAL.into())]
    time_zone: Signal<TimeZone>,
    /// Langue des dates : [`crate::date::locale`] en fournit plusieurs.
    #[prop(into, default = (&EN_US).into())]
    locale: Signal<&'static DateLocale>,
    /// Premier jour de la semaine, 0 pour dimanche. Par défaut, celui de la langue.
    #[prop(into, optional)]
    week_starts_on: MaybeProp<u32>,
    #[prop(into, default = EventCalendarLabels::default().into())] labels: Signal<EventCalendarLabels>,
    /// Première heure des vues graduées.
    #[prop(into, default = 0.into())]
    day_start_hour: Signal<i64>,
    /// Dernière heure des vues graduées.
    #[prop(into, default = 24.into())]
    day_end_hour: Signal<i64>,
    /// Durée d'un créneau choisi d'un clic, en minutes.
    #[prop(into, default = 30.into())]
    slot_duration: Signal<i64>,
    /// Pas sur lequel les gestes s'alignent, en minutes.
    #[prop(into, default = 15.into())]
    snap_duration: Signal<i64>,
    /// Nombre de jours de l'agenda.
    #[prop(into, default = 30.into())]
    agenda_days: Signal<i64>,
    /// Affiche toujours six semaines dans la vue du mois, pour que sa hauteur ne change pas d'un mois à l'autre.
    #[prop(into, default = true.into())]
    fixed_weeks: Signal<bool>,
    /// Montre les jours des mois voisins.
    #[prop(into, default = true.into())]
    show_outside_days: Signal<bool>,
    /// Ressources à réserver. Chacune a sa colonne dans la vue des ressources.
    #[prop(into, optional)]
    resources: Signal<Vec<EventCalendarResource>>,
    /// Jours du week-end, 0 pour dimanche.
    #[prop(into, default = vec![0, 6].into())]
    weekend_days: Signal<Vec<u32>>,
    #[prop(into, default = EventCalendarActivation::default().into())] activation: Signal<EventCalendarActivation>,
    /// Ordre des évènements. Par défaut : la priorité, puis le début.
    #[prop(into, optional)]
    event_order: Option<Callback<(Occurrence, Occurrence), Ordering>>,
    /// Calcule soi-même les répétitions d'un évènement.
    #[prop(into, optional)]
    occurrences_of: Option<OccurrencesOf>,

    /// Période affichée : c'est le moment de charger ses évènements.
    #[prop(into, optional)]
    on_range_change: Option<Callback<EventCalendarRange>>,
    /// Clic sur un évènement. `prevent_default` empêche sa sélection.
    #[prop(into, optional)]
    on_event_click: Option<Callback<(Occurrence, MouseEvent)>>,
    #[prop(into, optional)] on_event_double_click: Option<Callback<(Occurrence, MouseEvent)>>,
    /// Accepte, refuse ou corrige de nouveaux horaires.
    #[prop(into, optional)]
    on_event_update: Option<Callback<ProposedUpdate, UpdateDecision>>,
    /// Valide la place visée pendant le geste. Ne fait que signaler le refus : `on_event_update` doit aussi refuser.
    #[prop(into, optional)]
    can_drop_event: Option<Callback<ProposedUpdate, bool>>,
    /// Tentative de geste sur un évènement qui ne le permet pas.
    #[prop(into, optional)]
    on_drag_blocked: Option<Callback<EventCalendarBlocked>>,
    /// Clic sur un créneau libre.
    #[prop(into, optional)]
    on_slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    /// Créneau libre tracé.
    #[prop(into, optional)]
    on_select_slot: Option<Callback<ScheduleSlot>>,
    #[prop(into, optional)] can_select_slot: Option<Callback<ScheduleSlot, bool>>,
    /// Clic sur « +N ». Répondre faux empêche la liste de s'ouvrir.
    #[prop(into, optional)]
    on_more_click: Option<Callback<EventCalendarMore, bool>>,

    /// Heure en haut des vues graduées à l'ouverture.
    #[prop(into, default = 7.into())]
    scroll_to_hour: Signal<i64>,
    /// Trait du présent.
    #[prop(into, default = true.into())]
    now_indicator: Signal<bool>,
    /// Intervalle entre deux mises à jour du présent.
    #[prop(default = Duration::from_secs(30))]
    now_interval: Duration,
    /// Pas de la marge et des lignes des vues graduées, en minutes, de 5 à 240.
    #[prop(into, default = 60.into())]
    interval: Signal<i64>,
    /// Nombre d'évènements par case du mois. Par défaut, autant que la hauteur le permet.
    #[prop(into, optional)]
    max_events_per_cell: MaybeProp<usize>,
    /// Numéros des semaines dans la vue du mois.
    #[prop(into, optional)]
    week_numbers: Signal<bool>,
    /// Montre une touche à côté de chaque vue du menu. Le clavier reste à brancher par l'application.
    #[prop(into, default = true.into())]
    view_shortcuts: Signal<bool>,
    /// Laisse le calendrier prendre toute sa hauteur, et la page défiler.
    #[prop(into, optional)]
    page_scroll: Signal<bool>,
    /// Garde la barre de navigation en haut de la page.
    #[prop(into, optional)]
    sticky_nav: Signal<bool>,
    /// Classes d'un jour.
    #[prop(into, optional)]
    day_class: Option<Callback<Date, Option<String>>>,
    /// Classes d'aujourd'hui.
    #[prop(into, optional)]
    today_class: MaybeProp<String>,
    /// Bouton d'ajout au survol d'une case du mois. Il appelle `on_slot_click`.
    #[prop(into, optional)]
    day_add_button: Signal<bool>,
    /// Utilise les barres de défilement du navigateur.
    #[prop(into, optional)]
    native_scroll: Signal<bool>,
    #[prop(into, default = ButtonVariant::Ghost.into())] nav_button_variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] nav_button_size: Signal<ButtonSize>,
    /// Jours non travaillés, marqués dans toutes les vues.
    #[prop(into, optional)]
    off_days: MaybeProp<OffDays>,
    /// Classes ajoutées aux parties du calendrier.
    #[prop(into, optional)]
    classes: Signal<EventCalendarClasses>,
    /// Nombres de jours proposés par le menu des vues.
    #[prop(into, default = vec![5].into())]
    day_count_presets: Signal<Vec<i64>>,
    #[prop(into, default = EventCalendarNavTooltips::default().into())] nav_tooltips: Signal<EventCalendarNavTooltips>,
    /// Infobulle des évènements. Par défaut, celle du navigateur.
    #[prop(into, optional)]
    event_tooltip: MaybeProp<EventCalendarTooltip>,
    /// Durée en dessous de laquelle un évènement s'écrit sur une seule ligne, en minutes.
    #[prop(into, default = 45.into())]
    compact_event_minutes: Signal<i64>,
    /// Alignement de la liste ouverte par « +N ».
    #[prop(into, default = Align::Start.into())]
    more_popover_align: Signal<Align>,

    /// Contenu d'un évènement. `None` garde le contenu habituel.
    #[prop(into, optional)]
    render_event: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    /// Contenu d'un évènement dans l'agenda.
    #[prop(into, optional)]
    render_agenda_event: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    /// Contenu de l'infobulle d'un évènement.
    #[prop(into, optional)]
    render_event_tooltip: Option<Callback<EventCalendarEventState, Option<AnyView>>>,
    #[prop(into, optional)] render_month_cell: Option<Callback<EventCalendarMonthCell, AnyView>>,
    /// Fond d'une colonne de jour, sous les évènements.
    #[prop(into, optional)]
    render_day_background: Option<Callback<EventCalendarDayBounds, AnyView>>,
    #[prop(into, optional)] render_day_header: Option<Callback<EventCalendarDayHeader, AnyView>>,
    /// Étiquette d'une ligne de la marge. `None` garde l'heure.
    #[prop(into, optional)]
    render_time_gutter_slot: Option<Callback<Moment, Option<AnyView>>>,
    /// Ligne des journées entières : les jours, et leurs évènements.
    #[prop(into, optional)]
    render_all_day_section: Option<Callback<(Vec<Date>, Vec<EventCalendarSegment>), AnyView>>,
    /// Texte du bouton « +N ».
    #[prop(into, optional)]
    render_more: Option<Callback<EventCalendarMore, AnyView>>,
    /// Contenu de la liste ouverte par « +N ». Le second élément la ferme.
    #[prop(into, optional)]
    render_more_content: Option<Callback<(EventCalendarMore, Callback<()>), AnyView>>,
    #[prop(into, optional)] render_now_indicator: Option<Callback<Moment, AnyView>>,
    /// Contenu de l'agenda quand il n'y a aucun évènement.
    #[prop(into, optional)]
    render_no_events: Option<ViewFn>,
    #[prop(into, optional)] render_resource_header: Option<Callback<EventCalendarResource, AnyView>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let now = use_now_every(now_interval);
    let first = default_date.get_untracked().unwrap_or_else(|| now.get_untracked());
    let own_date = RwSignal::new(first);
    let own_events = RwSignal::new(default_events.get_untracked());
    let board = Board::new(
        Look {
            scroll_to_hour,
            now_indicator,
            interval,
            max_events: max_events_per_cell,
            week_numbers,
            shortcuts: view_shortcuts,
            page_scroll,
            sticky_nav,
            day_class,
            today_class,
            day_add_button,
            native_scroll,
            nav_variant: nav_button_variant,
            nav_size: nav_button_size,
            off_days,
            classes,
            day_count_presets,
            nav_tooltips,
            event_tooltip,
            compact_minutes: compact_event_minutes,
            more_align: more_popover_align,
        },
        Rules {
            zone: time_zone,
            locale,
            week_start: Signal::derive(move || week_starts_on.get().unwrap_or_else(|| locale.get().week_starts_on)),
            views: Signal::derive(move || {
                views.get().unwrap_or_else(|| {
                    let all = CalendarView::ALL.into_iter();
                    all.filter(|view| *view != CalendarView::Resource || !resources.with(Vec::is_empty)).collect()
                })
            }),
            hours: Signal::derive(move || (day_start_hour.get(), day_end_hour.get())),
            slot: slot_duration,
            snap: snap_duration,
            agenda_days,
            fixed_weeks,
            outside_days: show_outside_days,
            labels,
            resources,
            weekend_days,
            activation,
            loading,
        },
        Handlers {
            event_click: on_event_click,
            event_double_click: on_event_double_click,
            event_update: on_event_update,
            can_drop_event,
            drag_blocked: on_drag_blocked,
            slot_click: on_slot_click,
            select_slot: on_select_slot,
            can_select_slot,
            more_click: on_more_click,
            occurrences_of,
            event_order,
            range_change: on_range_change,
        },
        Renders {
            event: render_event,
            agenda_event: render_agenda_event,
            event_tooltip: render_event_tooltip,
            month_cell: render_month_cell,
            day_background: render_day_background,
            day_header: render_day_header,
            time_gutter_slot: render_time_gutter_slot,
            all_day_section: render_all_day_section,
            more: render_more,
            more_content: render_more_content,
            now_indicator: render_now_indicator,
            no_events: StoredValue::new(render_no_events),
            resource_header: render_resource_header,
        },
        State {
            view: Controlled::new(move || view.get(), default_view, on_view_change),
            date: Controlled::driven(move || date.get(), own_date, on_date_change),
            day_count: Controlled::new(move || day_count.get(), default_day_count, on_day_count_change),
            events: Controlled::driven(move || events.get(), own_events, on_events_change),
            selection: Controlled::new(move || selection.get(), default_selection, on_selection_change),
            interactions: Controlled::new(move || interactions.get(), default_interactions, on_interactions_change),
            view_settings: Controlled::new(move || view_settings.get(), default_view_settings, on_view_settings_change),
        },
        now,
    );
    Effect::new(move |before: Option<Vec<ScheduleEvent>>| {
        let events = default_events.get();
        if before.is_some_and(|before| before != events) {
            own_events.set(events.clone());
        }
        events
    });
    // L'heure du serveur, corrigée une fois la page ouverte. Ensuite, la date ne bouge plus d'elle-même.
    Effect::new(move |_| {
        let date = default_date.get().unwrap_or_else(|| now.get_untracked());
        if in_browser() && !board.navigated.get_value() && own_date.get_untracked() != date {
            own_date.set(date);
        }
    });
    let api = api.unwrap_or_default();
    api.bind(board);
    let news = board.news;
    let render = render
        .unwrap_or_else(As::div)
        .slot("event-calendar")
        .class(Signal::derive(move || cn!("flex min-h-0 min-w-0 flex-col text-xs", class.get().unwrap_or_default())))
        .with(board.root.capture());
    let inside = move || {
        view! {
            {children.map(|c| c())}
            <div data-slot="event-calendar-announcer" aria-live="polite" class="sr-only">
                {move || Some(news.get()).filter(|news| !news.is_empty())}
            </div>
        }
        .into_any()
    };
    view! {
        <Provider value=board>
            <Provider value=api>{render.view(Some(Box::new(inside)))}</Provider>
        </Provider>
    }
}

/// Vue en cours. Ses enfants, s'il y en a, la remplacent : lire alors la vue demandée avec [`use_event_calendar`].
#[component]
pub fn EventCalendarContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace certaines vues ; `None` garde celle de la bibliothèque.
    #[prop(into, optional)]
    render_view: Option<Callback<CalendarView, Option<AnyView>>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let shown = move |view: CalendarView| match view {
        CalendarView::Month => view! { <EventCalendarMonthView /> }.into_any(),
        CalendarView::Agenda => view! { <EventCalendarAgendaView /> }.into_any(),
        CalendarView::Resource => view! { <EventCalendarResourceView /> }.into_any(),
        view => view! { <EventCalendarTimeGrid view=view /> }.into_any(),
    };
    let current = move || {
        let view = board.view.get();
        render_view.and_then(|render| render.run(view)).unwrap_or_else(|| shown(view))
    };
    let class = move || {
        cn!(
            "relative flex min-h-0 min-w-0 flex-1 flex-col",
            "data-loading:pointer-events-none data-loading:opacity-60",
            board.class(|classes| classes.content),
            class.get().unwrap_or_default()
        )
    };
    view! {
        <div
            data-slot="event-calendar-content"
            data-view=move || board.view.get().as_str()
            data-loading=chip::truthy(move || board.rules.loading.get())
            class=class
        >
            {match children {
                Some(children) => children(),
                None => current.into_any(),
            }}
        </div>
    }
}
