//! Gantt : un arbre de lignes et leurs barres sur un axe du temps, du jour à l'année (ReUI, MIT).

mod axis;
mod bar;
mod chips;
mod gesture;
mod labels;
mod layout;
mod model;
mod nav;
mod options;
mod store;
mod track;
mod travel;
mod tree;
mod view;

pub use bar::{GANTT_COLORS, GanttBar, use_gantt_bar};
pub use labels::{GanttBarDescription, GanttLabels, GanttTitleContext};
pub use layout::GanttRow;
pub use model::{
    GanttBarLabel, GanttCenter, GanttLine, GanttLines, GanttOverlap, GanttReorder, GanttResource, GanttRowAlign,
    GanttScale, GanttScheduleMode, GanttSegment, GanttVariance,
};
pub use nav::{
    GanttDatePicker, GanttNav, GanttNavNext, GanttNavPrevious, GanttNavToday, GanttScaleSwitcher, GanttTitle,
    GanttToolbar,
};
pub use options::{GanttActivation, GanttColumn, GanttColumnAlign, GanttMetrics, GanttTreePanel, GanttZoom};
pub use store::{
    GanttApi, GanttBarState, GanttBaseline, GanttDrag, GanttRange, GanttRowBaseline, GanttSummary, use_gantt,
};
pub use view::GanttView;

use super::{ButtonSize, ButtonVariant};
use crate::behavior::{Controlled, in_browser};
use crate::date::locale::EN_US;
use crate::date::{DateLocale, Moment, TimeZone, use_now};
use crate::schedule::{
    Occurrence, OccurrencesOf, OffDays, ProposedUpdate, ScheduleEvent, ScheduleInteractions, ScheduleSelection,
    ScheduleSlot, UpdateDecision,
};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use std::cmp::Ordering;
use std::sync::Arc;
use store::{Board, BoardSetup, Handlers, Look, Renders, Rules};

/// Diagramme de Gantt. Contient en général [`GanttNav`] puis [`GanttView`].
#[component]
pub fn Gantt(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    /// Commandes, créées par l'appelant avec [`GanttApi::new`].
    #[prop(optional)]
    api: Option<GanttApi>,

    /// Lignes de l'arbre.
    #[prop(into, optional)]
    resources: Signal<Vec<GanttResource>>,
    /// Évènements imposés. Sans cette prop, le Gantt garde les siens.
    #[prop(into, optional)]
    events: MaybeProp<Vec<ScheduleEvent>>,
    /// Évènements de départ. S'ils changent ensuite, ils remplacent ceux qui sont affichés.
    #[prop(into, optional)]
    default_events: Signal<Vec<ScheduleEvent>>,
    #[prop(into, optional)] on_events_change: Option<Callback<Vec<ScheduleEvent>>>,
    #[prop(into, optional)] scale: MaybeProp<GanttScale>,
    #[prop(optional)] default_scale: GanttScale,
    #[prop(into, optional)] on_scale_change: Option<Callback<GanttScale>>,
    /// Date affichée, si l'appelant la pilote.
    #[prop(into, optional)]
    date: MaybeProp<Moment>,
    /// Date de départ. Par défaut, le présent.
    #[prop(into, optional)]
    default_date: MaybeProp<Moment>,
    #[prop(into, optional)] on_date_change: Option<Callback<Moment>>,
    #[prop(into, optional)] selection: MaybeProp<ScheduleSelection>,
    #[prop(optional)] default_selection: ScheduleSelection,
    #[prop(into, optional)] on_selection_change: Option<Callback<ScheduleSelection>>,
    #[prop(into, optional)] interactions: MaybeProp<ScheduleInteractions>,
    #[prop(optional)] default_interactions: ScheduleInteractions,
    #[prop(into, optional)] on_interactions_change: Option<Callback<ScheduleInteractions>>,
    /// Recouvre le Gantt d'un message d'attente.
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
    #[prop(into, default = GanttLabels::default().into())] labels: Signal<GanttLabels>,
    /// Durée minimale d'un créneau tracé, en minutes.
    #[prop(into, default = 30.into())]
    slot_duration: Signal<i64>,
    /// Pas de la grille à l'échelle du jour, en minutes. Aux autres échelles, c'est la journée.
    #[prop(into, default = 15.into())]
    snap_duration: Signal<i64>,
    /// Date avant laquelle on ne peut pas aller.
    #[prop(into, optional)]
    min_date: MaybeProp<Moment>,
    /// Date après laquelle on ne peut pas aller.
    #[prop(into, optional)]
    max_date: MaybeProp<Moment>,
    #[prop(into, default = GanttActivation::default().into())] activation: Signal<GanttActivation>,
    /// Périodes que le défilement peut ajouter de chaque côté avant de faire glisser la date.
    #[prop(into, default = 12.into())]
    max_range_window: Signal<usize>,
    /// Nombre d'évènements simultanés par ligne. Une ligne peut avoir son propre réglage.
    #[prop(into, default = GanttScheduleMode::Multiple.into())]
    schedule_mode: Signal<GanttScheduleMode>,
    /// Que faire d'un geste qui ferait se chevaucher deux évènements d'une ligne.
    #[prop(into, default = GanttOverlap::Allow.into())]
    overlap: Signal<GanttOverlap>,
    /// Annule le geste relâché sur une place que `can_drop_event` refuse.
    #[prop(into, optional)]
    enforce_can_drop: Signal<bool>,
    /// Ordre des évènements. Par défaut : la priorité, puis le début.
    #[prop(into, optional)]
    event_order: Option<Callback<(Occurrence, Occurrence), Ordering>>,
    /// Calcule soi-même les répétitions d'un évènement.
    #[prop(into, optional)]
    occurrences_of: Option<OccurrencesOf>,

    #[prop(into, optional)] on_range_change: Option<Callback<GanttRange>>,
    #[prop(into, optional)] on_event_click: Option<Callback<(Occurrence, MouseEvent)>>,
    #[prop(into, optional)] on_event_double_click: Option<Callback<(Occurrence, MouseEvent)>>,
    /// Accepte, refuse ou corrige de nouveaux horaires.
    #[prop(into, optional)]
    on_event_update: Option<Callback<ProposedUpdate, UpdateDecision>>,
    /// Valide la place visée pendant le geste.
    #[prop(into, optional)]
    can_drop_event: Option<Callback<ProposedUpdate, bool>>,
    /// Clic sur un créneau libre. Sans cette prop, il passe par `on_select_slot`.
    #[prop(into, optional)]
    on_slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    /// Créneau libre choisi ou tracé.
    #[prop(into, optional)]
    on_select_slot: Option<Callback<ScheduleSlot>>,
    #[prop(into, optional)] can_select_slot: Option<Callback<ScheduleSlot, bool>>,
    /// Demande d'une nouvelle ligne à la racine, à ce rang.
    #[prop(into, optional)]
    on_create_task: Option<Callback<usize>>,
    #[prop(into, default = true.into())] can_create_task: Signal<bool>,
    #[prop(into, optional)] on_resource_click: Option<Callback<(GanttRow, MouseEvent)>>,
    #[prop(into, optional)] on_resource_double_click: Option<Callback<(GanttRow, MouseEvent)>>,
    /// Permet de déplacer les lignes. L'appelant adopte alors `resources`, l'arbre réordonné.
    #[prop(into, optional)]
    on_resource_reorder: Option<Callback<GanttReorder>>,
    #[prop(into, optional)] can_reorder_resource: Option<Callback<GanttReorder, bool>>,
    /// Ligne relâchée à une place que `can_reorder_resource` refuse.
    #[prop(into, optional)]
    on_resource_reorder_reject: Option<Callback<GanttReorder>>,

    /// Trait du présent.
    #[prop(into, default = true.into())]
    now_indicator: Signal<bool>,
    /// Durée d'une colonne à l'échelle du jour, en minutes.
    #[prop(into, default = 60.into())]
    interval: Signal<i64>,
    /// Utilise les barres de défilement du navigateur.
    #[prop(into, optional)]
    native_scroll: Signal<bool>,
    /// Propose un créneau sous le pointeur, sur les lignes libres.
    #[prop(into, optional)]
    schedule_hint: Signal<bool>,
    #[prop(into, default = GanttCenter::Now.into())] initial_center: Signal<GanttCenter>,
    /// Un appui sur une ligne libre trace un créneau, au lieu de faire défiler.
    #[prop(into, optional)]
    drag_create: Signal<bool>,
    /// Affiche « Add task » sous l'arbre, si `on_create_task` est fourni.
    #[prop(into, optional)]
    create_task_hint: Signal<bool>,
    #[prop(into, default = true.into())] zoom_control: Signal<bool>,
    /// Zoome avec Ctrl et la molette, ou en pinçant le pavé tactile.
    #[prop(into, default = true.into())]
    wheel_zoom: Signal<bool>,
    /// Zoom imposé, 1 pour la taille normale.
    #[prop(into, optional)]
    zoom: MaybeProp<f64>,
    #[prop(default = 1.0)] default_zoom: f64,
    #[prop(into, optional)] on_zoom_change: Option<Callback<f64>>,
    #[prop(into, default = GanttZoom::default().into())] zoom_range: Signal<GanttZoom>,
    #[prop(into, default = ButtonVariant::Ghost.into())] nav_button_variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] nav_button_size: Signal<ButtonSize>,
    /// Garde la barre de navigation en haut de la page.
    #[prop(into, optional)]
    sticky_nav: Signal<bool>,
    /// Jours non travaillés. Par défaut, les week-ends.
    #[prop(into, default = OffDays::default().into())]
    off_days: Signal<OffDays>,
    /// Colonnes de l'arbre, après le nom.
    #[prop(into, optional)]
    columns: Signal<Vec<GanttColumn>>,
    /// Contenu fixe à la fin de l'en-tête de l'arbre, par exemple un menu des colonnes.
    #[prop(into, optional)]
    columns_menu: Option<ViewFn>,
    #[prop(into, default = GanttTreePanel::default().into())] tree_panel: Signal<GanttTreePanel>,
    #[prop(into, optional)] on_tree_width_change: Option<Callback<f64>>,
    #[prop(into, default = GanttLines::VERTICAL.into())] timeline_lines: Signal<GanttLines>,
    #[prop(into, default = GanttBarLabel::Inside.into())] bar_label: Signal<GanttBarLabel>,
    /// Pastilles au bord de l'axe, qui ramènent aux barres hors de vue.
    #[prop(into, default = true.into())]
    offscreen_indicators: Signal<bool>,
    /// Ajoute des périodes quand le défilement approche du bord.
    #[prop(into, default = true.into())]
    infinite_scroll: Signal<bool>,
    #[prop(into, default = GanttMetrics::default().into())] metrics: Signal<GanttMetrics>,
    /// Cases à cocher des lignes sans enfants.
    #[prop(into, default = true.into())]
    row_checkboxes: Signal<bool>,
    #[prop(into, optional)] selected_rows: MaybeProp<Vec<String>>,
    #[prop(into, optional)] on_selected_rows_change: Option<Callback<Vec<String>>>,
    /// Lignes repliées, si l'appelant les pilote.
    #[prop(into, optional)]
    collapsed_groups: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_collapsed_groups: crate::Values,
    #[prop(into, optional)] on_collapsed_groups_change: Option<Callback<Vec<String>>>,
    /// Permet de planifier aussi sur les lignes qui en contiennent d'autres.
    #[prop(into, optional)]
    parent_scheduling: Signal<bool>,
    /// Résume les barres contenues dans une ligne qui n'en a pas elle-même.
    #[prop(into, default = true.into())]
    summary_bars: Signal<bool>,
    /// Montre les périodes prévues derrière les barres.
    #[prop(into, default = true.into())]
    baseline_bars: Signal<bool>,
    /// Relie par une flèche les évènements qui dépendent l'un de l'autre.
    #[prop(into, default = true.into())]
    dependency_lines: Signal<bool>,
    #[prop(into, default = GanttRowAlign::Start.into())] row_align: Signal<GanttRowAlign>,
    /// Classes des barres.
    #[prop(into, optional)]
    event_class: MaybeProp<String>,
    /// Classes des périodes prévues.
    #[prop(into, optional)]
    baseline_class: MaybeProp<String>,
    /// Classes des flèches.
    #[prop(into, optional)]
    dependency_class: MaybeProp<String>,

    /// Contenu d'une barre.
    #[prop(into, optional)]
    render_event: Option<Callback<GanttBarState, AnyView>>,
    /// Éléments du menu contextuel d'une barre.
    #[prop(into, optional)]
    render_event_menu: Option<Callback<Occurrence, AnyView>>,
    /// Titre d'une ligne de l'arbre.
    #[prop(into, optional)]
    render_resource_label: Option<Callback<GanttRow, AnyView>>,
    /// Éléments du menu contextuel d'une ligne de l'arbre.
    #[prop(into, optional)]
    render_resource_menu: Option<Callback<GanttRow, AnyView>>,
    /// Contenu affiché quand il n'y a aucune ligne.
    #[prop(into, optional)]
    render_no_resources: Option<ViewFn>,
    /// Remplace la copie de la barre qu'on déplace.
    #[prop(into, optional)]
    render_drag_preview: Option<Callback<GanttDrag, AnyView>>,
    /// Remplace le trait et les horaires du bord qu'on tire.
    #[prop(into, optional)]
    render_resize_indicator: Option<Callback<GanttDrag, AnyView>>,
    /// Remplace le repère du créneau proposé.
    #[prop(into, optional)]
    render_schedule_hint: Option<Callback<ScheduleSlot, AnyView>>,
    #[prop(into, optional)] render_summary: Option<Callback<GanttSummary, AnyView>>,
    #[prop(into, optional)] render_baseline: Option<Callback<GanttBaseline, AnyView>>,
    #[prop(into, optional)] render_row_baseline: Option<Callback<GanttRowBaseline, AnyView>>,
    /// Calcule l'avancement d'une ligne à partir des évènements qu'elle contient. Par défaut, leur moyenne pondérée par
    /// la durée.
    #[prop(into, optional)]
    summary_progress: Option<Callback<(GanttResource, Vec<Arc<ScheduleEvent>>), Option<f64>>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let now = use_now();
    let first = default_date.get_untracked().unwrap_or_else(|| now.get_untracked());
    let own_date = RwSignal::new(first);
    let own_events = RwSignal::new(default_events.get_untracked());
    let board = Board::new(BoardSetup {
        look: Look {
            now_indicator,
            interval,
            native_scroll,
            schedule_hint,
            initial_center,
            drag_create,
            create_task_hint,
            zoom_control,
            wheel_zoom,
            nav_variant: nav_button_variant,
            nav_size: nav_button_size,
            off_days,
            columns,
            tree_panel,
            lines: timeline_lines,
            bar_label,
            offscreen_indicators,
            infinite_scroll,
            zoom_range,
            metrics,
            sticky_nav,
            row_checkboxes,
            parent_scheduling,
            summary_bars,
            baseline_bars,
            dependency_lines,
            schedule_mode,
            row_align,
            event_class,
            baseline_class,
            dependency_class,
        },
        rules: Rules {
            zone: time_zone,
            locale,
            week_start: Signal::derive(move || week_starts_on.get().unwrap_or_else(|| locale.get().week_starts_on)),
            slot: slot_duration,
            snap: snap_duration,
            labels,
            min: min_date,
            max: max_date,
            activation,
            max_window: max_range_window,
            resources,
            overlap,
            enforce_can_drop,
            can_create_task,
            loading,
        },
        on: Handlers {
            event_click: on_event_click,
            event_double_click: on_event_double_click,
            event_update: on_event_update,
            can_drop_event,
            slot_click: on_slot_click,
            select_slot: on_select_slot,
            can_select_slot,
            create_task: on_create_task,
            resource_click: on_resource_click,
            resource_double_click: on_resource_double_click,
            resource_reorder: on_resource_reorder,
            can_reorder_resource,
            reorder_reject: on_resource_reorder_reject,
            tree_width_change: on_tree_width_change,
            summary_progress,
            occurrences_of,
            event_order,
            range_change: on_range_change,
        },
        render: Renders {
            event: render_event,
            event_menu: render_event_menu,
            resource_label: render_resource_label,
            resource_menu: render_resource_menu,
            no_resources: StoredValue::new(render_no_resources),
            columns_menu: StoredValue::new(columns_menu),
            drag_preview: render_drag_preview,
            resize_indicator: render_resize_indicator,
            schedule_hint: render_schedule_hint,
            summary: render_summary,
            baseline: render_baseline,
            row_baseline: render_row_baseline,
        },
        scale: Controlled::new(move || scale.get(), default_scale, on_scale_change),
        date: Controlled::driven(move || date.get(), own_date, on_date_change),
        stored_events: Controlled::driven(move || events.get(), own_events, on_events_change),
        selection: Controlled::new(move || selection.get(), default_selection, on_selection_change),
        interactions: Controlled::new(move || interactions.get(), default_interactions, on_interactions_change),
        collapsed: Controlled::new(
            move || collapsed_groups.get(),
            default_collapsed_groups.0,
            on_collapsed_groups_change,
        ),
        selected_rows: Controlled::new(move || selected_rows.get(), Vec::new(), on_selected_rows_change),
        zoom: Controlled::new(move || zoom.get(), default_zoom, on_zoom_change),
        now,
    });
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
        .slot("gantt")
        .class(Signal::derive(move || {
            cn!("text-foreground flex min-h-0 min-w-0 flex-col text-xs", class.get().unwrap_or_default())
        }))
        .with(board.parts.root.capture());
    let inside = move || {
        view! {
            {children.map(|c| c())}
            <div data-slot="gantt-announcer" aria-live="polite" class="sr-only">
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
