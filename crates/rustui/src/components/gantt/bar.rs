//! Barre d'un évènement : sélection, clics, gestes, infobulle et menu contextuel.

use super::gesture::Kind;
use super::labels::GanttBarDescription;
use super::model::{GanttResource, GanttSegment, GanttVariance, baseline_of};
use super::nav::truthy;
use super::store::{Board, GanttBarState};
use crate::components::context_menu::context_menu_content;
use crate::components::event_calendar::EVENT_CALENDAR_COLORS;
use crate::components::tooltip::{TooltipArea, tooltip_area};
use crate::components::{ContextMenu, ContextMenuTrigger, Tooltip, TooltipContent, TooltipProvider};
use crate::icons::{Icon, lucide};
use crate::overlay::Side;
use crate::overlay::parts::fixed;
use crate::schedule::{Occurrence, UpdateSource};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{MouseEvent, PointerEvent};
use std::sync::Arc;

/// Couleurs proposées pour les barres, lisibles en clair et en sombre : leur nom et leur valeur.
pub const GANTT_COLORS: [(&str, &str); 10] = EVENT_CALENDAR_COLORS;

/// Geste en cours, tel que les attributs `data-*` le nomment.
pub(super) const fn gesture_name(source: UpdateSource) -> &'static str {
    match source {
        UpdateSource::ResizeStart => "resize-start",
        UpdateSource::ResizeEnd => "resize-end",
        _ => "move",
    }
}

pub(super) fn color_or_primary(color: Option<&str>) -> String {
    color.unwrap_or("var(--color-primary)").to_string()
}

/// Avancement arrondi, de 0 à 100.
fn progress_of(one: &Occurrence) -> Option<i64> {
    one.event.progress.map(|progress| (progress + 0.5).floor().clamp(0.0, 100.0) as i64)
}

/// Barre à laquelle appartient l'appelant : à lire depuis le contenu d'un [`GanttBar`] ou de `render_event`.
pub fn use_gantt_bar() -> GanttBarState {
    expect_context::<GanttBarState>()
}

/// Barre d'un évènement : sélection, clics, déplacement, infobulle et menu contextuel. [`GanttView`](super::GanttView)
/// les pose lui-même ; ce composant sert à composer une autre vue, dans un [`Gantt`](super::Gantt).
#[component]
pub fn GanttBar(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément rendu à la place du bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into)] segment: Signal<GanttSegment>,
    /// Le titre s'affiche à côté de la barre : elle reste vide.
    #[prop(into, optional)]
    label_outside: Signal<bool>,
    /// Titre de la ligne, annoncé par les lecteurs d'écran. Par défaut, celui de la ligne de l'évènement.
    #[prop(into, optional)]
    row_title: MaybeProp<String>,
    /// Contenu de la barre, à la place du titre et des horaires.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let occurrence = Memo::new(move |_| segment.with(|segment| segment.occurrence.clone()));
    let is_selected = Memo::new(move |_| {
        let selection = board.selection.get();
        occurrence.with(|one| selection.keys.contains(&one.key))
    });
    let gesture = Memo::new(move |_| {
        board.drag.with(|drag| {
            let drag = drag.as_ref()?;
            occurrence.with(|one| one.key == drag.occurrence.key).then(|| gesture_name(drag.source))
        })
    });
    let progress = Memo::new(move |_| occurrence.with(progress_of));
    let milestone = Memo::new(move |_| occurrence.with(Occurrence::is_milestone));
    let plan =
        Memo::new(move |_| occurrence.with(|one| baseline_of(&one.event)).filter(|_| board.look.baseline_bars.get()));
    let time = Memo::new(move |_| occurrence.with(|one| board.event_time(one.range(), one.event.all_day)));
    let planned = Memo::new(move |_| {
        let all_day = occurrence.with(|one| one.event.all_day);
        plan.get().map(|plan| (board.rules.labels.get().planned)(&board.event_time(plan, all_day)))
    });
    let title = Memo::new(move |_| occurrence.with(|one| one.event.title.clone()));
    let continues = Memo::new(move |_| segment.with(|one| (one.continues_before, one.continues_after)));
    let can_resize = Memo::new(move |_| occurrence.with(|one| board.can_resize(one)));

    let row_of_event = move || {
        let id = occurrence.with(|one| one.event.resource_id.clone())?;
        board.rules.resources.with(|rows| GanttResource::find(rows, &id).map(|row| row.title.clone()))
    };
    let name = move || {
        let labels = board.rules.labels.get();
        let (before, after) = continues.get();
        let description = GanttBarDescription {
            title: title.get(),
            time: time.get(),
            milestone: milestone.get().then_some(labels.milestone),
            row: row_title.get().or_else(row_of_event),
            progress: progress.get().map(labels.progress),
            planned: planned.get(),
            continues: before || after,
        };
        Some((labels.bar)(&labels, description))
    };
    let variance = move || {
        let plan = plan.get()?;
        Some(occurrence.with(|one| GanttVariance::of(one.event.end, plan.end)).as_str().to_string())
    };
    let class = move || {
        let (before, after) = continues.get();
        cn!(
            "group/gantt-bar-group text-foreground @container relative flex w-full min-w-0 cursor-pointer touch-none items-center gap-1.5 overflow-hidden rounded-sm px-1.5 py-0.5 text-start leading-normal select-none",
            "focus-visible:ring-ring/50 outline-none focus-visible:ring-2",
            "bg-(--gantt-event-color)/20 hover:bg-(--gantt-event-color)/30",
            "data-[drag-kind=move]:opacity-0",
            "data-[drag-kind=resize-start]:opacity-40 data-[drag-kind=resize-end]:opacity-40",
            "data-selected:bg-(--gantt-event-color)/30",
            if milestone.get() {
                "justify-center bg-transparent px-0 hover:bg-transparent data-selected:bg-transparent"
            } else {
                ""
            },
            if before { "rounded-s-none" } else { "" },
            if after { "rounded-e-none" } else { "" },
            board.look.event_class.get().unwrap_or_default(),
            class.get().unwrap_or_default()
        )
    };
    let color = move || {
        let color = occurrence.with(|one| color_or_primary(one.event.color.as_deref()));
        Some(format!("--gantt-event-color:{color}"))
    };

    let render = render
        .unwrap_or_else(As::button)
        .slot("gantt-bar")
        .class(Signal::derive(class))
        .attrs([
            ("type", fixed("button")),
            ("data-milestone", truthy(move || milestone.get())),
            ("data-all-day", truthy(move || occurrence.with(|one| one.event.all_day))),
            ("data-recurring", truthy(move || occurrence.with(Occurrence::is_recurring))),
            ("data-selected", truthy(move || is_selected.get())),
            ("data-dragging", truthy(move || gesture.get().is_some())),
            ("data-drag-kind", Signal::derive(move || gesture.get().map(str::to_string))),
            ("data-past", truthy(move || occurrence.with(|one| one.end) < board.now.get())),
            ("data-label-outside", truthy(move || label_outside.get())),
            ("data-progress", Signal::derive(move || progress.get().map(|progress| progress.to_string()))),
            ("data-completed", truthy(move || progress.get() == Some(100))),
            ("data-baseline", truthy(move || plan.get().is_some())),
            ("data-baseline-variance", Signal::derive(variance)),
            ("aria-label", Signal::derive(name)),
            ("style", Signal::derive(color)),
        ])
        .on(ev::pointerdown, move |ev: PointerEvent| {
            ev.stop_propagation();
            let segment = segment.get_untracked();
            if ev.button() == 0 && untrack(|| board.can_move(&segment.occurrence)) {
                let row = segment.occurrence.event.resource_id.clone();
                board.begin(Kind::Move, &ev, Some(&segment), row);
            }
        })
        .on(ev::click, move |ev: MouseEvent| {
            ev.stop_propagation();
            if !board.gestures.just_ended() {
                let one = occurrence.get_untracked();
                board.select_event(&one.key, false);
                if let Some(click) = board.on.event_click {
                    click.run((one, ev));
                }
            }
        })
        .on(ev::dblclick, move |ev: MouseEvent| {
            ev.stop_propagation();
            if let Some(click) = board.on.event_double_click {
                click.run((occurrence.get_untracked(), ev));
            }
        });

    let is_custom = children.is_some() || board.render.event.is_some();
    let default_content = move || {
        (!label_outside.get() && !milestone.get()).then(|| {
            view! {
                {move || {
                    occurrence
                        .with(Occurrence::is_recurring)
                        .then(|| view! { <Icon icon=lucide::REPEAT_ICON class="size-2.5 shrink-0 opacity-70" /> })
                }}
                <span class="truncate font-medium">{move || title.get()}</span>
                {move || {
                    let shown = !occurrence.with(|one| one.event.all_day) && !continues.get().0;
                    shown
                        .then(|| {
                            view! {
                                <span class="text-muted-foreground hidden truncate @[8rem]:inline">
                                    {move || time.get()}
                                </span>
                            }
                        })
                }}
            }
        })
    };
    let state = GanttBarState {
        segment,
        is_dragging: Signal::derive(move || gesture.get().is_some()),
        is_selected: is_selected.into(),
    };
    let content = move || match (&children, board.render.event) {
        (Some(children), _) => children(),
        (None, Some(render)) => render.run(state),
        (None, None) => default_content.into_any(),
    };
    let diamond = move || {
        (milestone.get() && !is_custom).then(|| {
            let class = move || {
                cn!(
                    "size-2.5 shrink-0 rotate-45 rounded-[2px] border border-(--gantt-event-color) bg-(--gantt-event-color)/80",
                    if is_selected.get() { "ring-ring/50 ring-2" } else { "" }
                )
            };
            view! { <span aria-hidden="true" data-slot="gantt-bar-milestone" class=class></span> }
        })
    };
    let done = move || {
        let progress = progress.get().filter(|_| !milestone.get())?;
        Some(view! {
            <span
                aria-hidden="true"
                data-slot="gantt-bar-progress"
                class="pointer-events-none absolute inset-y-0 start-0 border-e border-(--gantt-event-color)/65 bg-(--gantt-event-color)/40 data-full:border-e-0"
                data-full=(progress == 100).then_some("true")
                style=format!("width:{progress}%")
            ></span>
            {(progress == 100 && !is_custom)
                .then(|| view! { <Icon icon=lucide::CHECK_ICON class="relative size-2.5 shrink-0 opacity-80" /> })}
        })
    };
    let edges = move || {
        can_resize.get().then(|| {
            let (before, after) = continues.get();
            view! {
                {(!before).then(|| edge(board, segment, Kind::ResizeStart))}
                {(!after).then(|| edge(board, segment, Kind::ResizeEnd))}
            }
        })
    };
    let inside = move || view! { {diamond} {done} {content()} {edges} }.into_any();

    let tip = RwSignal::new(false);
    let tooltip = move |menu: bool| {
        // Réservée au survol : le focus qui revient sur la barre après un dialogue ne doit pas l'ouvrir.
        let trigger = move || {
            let render = tooltip_area(render, TooltipArea::hover());
            if menu {
                view! { <ContextMenuTrigger render=render>{inside()}</ContextMenuTrigger> }.into_any()
            } else {
                render.view(Some(Box::new(inside)))
            }
        };
        view! {
            <Tooltip
                open=Signal::derive(move || tip.get() && !board.is_busy())
                on_open_change=move |next: bool| tip.set(next)
            >
                {trigger()}
                <TooltipContent side=Side::Top class="pointer-events-none">
                    <div class="font-medium">{move || title.get()}</div>
                    <div class="opacity-80">{move || time.get()}</div>
                    {move || planned.get().map(|planned| view! { <div class="opacity-80">{planned}</div> })}
                </TooltipContent>
            </Tooltip>
        }
    };
    let bar = move || match board.render.event_menu {
        Some(menu) => {
            let children: ChildrenFn = Arc::new(move || (move || menu.run(occurrence.get())).into_any());
            // Lu dans le contexte du menu, que `ContextMenu` installe.
            let content = move || context_menu_content("gantt-bar-menu", "min-w-44", children.clone());
            view! {
            <ContextMenu>
                <TooltipProvider delay=500.0 close_delay=0.0 timeout=300.0>{tooltip(true)}</TooltipProvider>
                {content()}
            </ContextMenu>
            }
            .into_any()
        }
        None => view! {
            <TooltipProvider delay=500.0 close_delay=0.0 timeout=300.0>{tooltip(false)}</TooltipProvider>
        }
        .into_any(),
    };
    view! { <Provider value=state>{bar()}</Provider> }
}

/// Poignée qui change le début ou la fin.
fn edge(board: Board, segment: Signal<GanttSegment>, kind: Kind) -> impl IntoView {
    let start = kind == Kind::ResizeStart;
    let class = if start {
        "absolute inset-y-0 start-0.5 flex w-2 cursor-ew-resize items-center justify-start opacity-0 group-hover/gantt-bar-group:opacity-100 pointer-coarse:opacity-100"
    } else {
        "absolute inset-y-0 end-0.5 flex w-2 cursor-ew-resize items-center justify-end opacity-0 group-hover/gantt-bar-group:opacity-100 pointer-coarse:opacity-100"
    };
    let pressed = move |ev: PointerEvent| {
        let segment = segment.get_untracked();
        if ev.button() == 0 && untrack(|| board.can_resize(&segment.occurrence)) {
            ev.stop_propagation();
            ev.prevent_default();
            let row = segment.occurrence.event.resource_id.clone();
            board.begin(kind, &ev, Some(&segment), row);
        }
    };
    view! {
        <span
            data-slot="gantt-resize-handle"
            data-edge=if start { "start" } else { "end" }
            class=class
            on:pointerdown=pressed
        >
            <span aria-hidden="true" class="bg-foreground/40 h-2.5 w-0.5 rounded-full"></span>
        </span>
    }
}
