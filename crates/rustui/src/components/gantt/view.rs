//! Corps du Gantt : l'arbre, la séparation et l'axe, côte à côte.

use super::axis::{Axis, AxisSetup};
use super::bar::gesture_name;
use super::chips::chips;
use super::gesture::{hold_cursor, is_rtl};
use super::layout::{GanttRow, Heights, LayoutSetup, RowBars, lay_out, mean_progress, rows_of};
use super::model::GanttReorder;
use super::nav::truthy;
use super::options::{GanttMetrics, GanttTreePanel};
use super::store::{Board, GanttDrag};
use super::track::timeline;
use super::travel::{Travel, link_hover};
use super::tree::tree;
use crate::components::misc::Orientation;
use crate::components::scroll_area::{Area, scroll_content};
use crate::components::{
    Button, ButtonSize, ButtonVariant, ScrollArea, ScrollBar, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
    button_as,
};
use crate::icons::{Icon, lucide};
use crate::overlay::Side;
use crate::overlay::dom::{Slot, num, observe_size};
use crate::overlay::parts::{Text, own_class};
use crate::schedule::{MomentRange, UpdateSource};
use crate::{As, cn};
use leptos::prelude::*;
use leptos::web_sys::{KeyboardEvent, PointerEvent};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Ligne tenue par sa poignée, et où elle irait.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reorder {
    pub id: String,
    /// Haut du repère dans l'arbre, en pixels.
    pub top: f64,
    pub valid: bool,
    pub proposal: Option<GanttReorder>,
}

/// Mise en page du Gantt, partagée par l'arbre et l'axe.
#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub board: Board,
    pub travel: Travel,
    pub axis: Memo<Arc<Axis>>,
    pub rows: Memo<Vec<GanttRow>>,
    pub bars: Memo<HashMap<String, Arc<RowBars>>>,
    pub heights: Memo<Heights>,
    /// Largeur de l'axe, en rem.
    pub width: Memo<f64>,
    /// Évènements d'où part un lien : leur titre lui laisse la place.
    pub sources: Memo<HashSet<String>>,
    pub reorder: RwSignal<Option<Reorder>>,
    /// L'arbre propose d'ajouter une ligne.
    pub can_add: Memo<bool>,
    /// Largeur de l'arbre, une fois limitée par celle du Gantt.
    pub tree_width: Memo<f64>,
}

/// Largeur de l'arbre : celle demandée, tant que l'axe garde la sienne.
fn fitted(width: f64, panel: GanttTreePanel, metrics: GanttMetrics, container: f64) -> f64 {
    if container <= 0.0 {
        return width;
    }
    let ceiling = container - metrics.min_timeline_width - 1.0;
    let floor = panel.min_width.min(ceiling.max(0.0));
    width.min(ceiling).max(floor.min(container - 1.0))
}

fn bounded(width: f64, panel: GanttTreePanel) -> f64 {
    width.max(panel.min_width).min(panel.max_width)
}

impl Sheet {
    fn new(board: Board, wanted: RwSignal<f64>, container: RwSignal<f64>) -> Self {
        let Board { look, rules, on, .. } = board;
        let axis = Memo::new(move |_| {
            let scale = board.scale.get();
            Arc::new(Axis::new(AxisSetup {
                scale,
                range: board.range.get().0,
                zone: rules.zone.get(),
                interval: look.interval.get().clamp(15, 240),
                week_start: rules.week_start.get(),
                locale: rules.locale.get(),
                labels: &rules.labels.get(),
                off_days: &look.off_days.get(),
                today: board.today.get(),
                unit_width: look.metrics.get().unit_width(scale),
            }))
        });
        let rows = Memo::new(move |_| {
            let collapsed = board.collapsed.get();
            rules.resources.with(|resources| rows_of(resources, &collapsed))
        });
        let heights = Memo::new(move |_| {
            let GanttMetrics { lane_height, lane_gap, row_padding, min_row_height, .. } = look.metrics.get();
            Heights { lane: lane_height, gap: lane_gap, padding: row_padding, row: min_row_height }
        });
        let lanes = StoredValue::new(HashMap::new());
        let settled = Memo::new(move |_| {
            let mode = look.schedule_mode.get();
            let (summaries, baselines) = (look.summary_bars.get(), look.baseline_bars.get());
            let (range, heights, labels) = (board.range.get().0, heights.get(), rules.labels.get());
            let mut known = lanes.get_value();
            let found = rows.with(|rows| {
                board.occurrences.with(|occurrences| {
                    board.events.with(|events| {
                        let setup = LayoutSetup {
                            rows,
                            occurrences,
                            events,
                            range,
                            heights,
                            mode,
                            summaries,
                            baselines,
                            labels: &labels,
                            progress: &|resource, events| match on.summary_progress {
                                Some(progress) => progress.run((resource.clone(), events.to_vec())),
                                None => mean_progress(events),
                            },
                        };
                        lay_out(&setup, &mut known)
                    })
                })
            });
            lanes.set_value(known);
            found
        });
        let bars = Memo::new(move |_| {
            let mut bars = settled.get();
            let draft = board.draft.get().and_then(|draft| Some((draft.resource_id?, draft.start, draft.end)));
            if let Some((id, start, end)) = draft
                && let Some(row) = bars.get_mut(&id)
            {
                *row = Arc::new(row.with_draft(MomentRange::new(start, end), heights.get()));
            }
            bars
        });
        Self {
            board,
            travel: Travel::new(board),
            axis,
            rows,
            bars,
            heights,
            width: Memo::new(move |_| axis.get().width(board.zoomed())),
            sources: Memo::new(move |_| {
                if !look.dependency_lines.get() {
                    return HashSet::new();
                }
                board.events.with(|events| events.iter().flat_map(|event| event.dependencies.clone()).collect())
            }),
            reorder: RwSignal::new(None),
            can_add: Memo::new(move |_| {
                look.create_task_hint.get() && on.create_task.is_some() && rules.can_create_task.get()
            }),
            tree_width: Memo::new(move |_| {
                let panel = look.tree_panel.get();
                fitted(bounded(wanted.get(), panel), panel, look.metrics.get(), container.get())
            }),
        }
    }

    /// Ligne de cet identifiant. Retirée, elle garde sa dernière valeur le temps de disparaître.
    pub fn row(self, first: GanttRow) -> Memo<GanttRow> {
        let id = first.resource.id.clone();
        Memo::new(move |before: Option<&GanttRow>| {
            let found = self.rows.with(|rows| rows.iter().find(|row| row.resource.id == id).cloned());
            found.or_else(|| before.cloned()).unwrap_or_else(|| first.clone())
        })
    }

    /// Barres de cette ligne.
    pub fn bars_of(self, id: String) -> Memo<Arc<RowBars>> {
        Memo::new(move |before: Option<&Arc<RowBars>>| {
            let found = self.bars.with(|bars| bars.get(&id).cloned());
            found.or_else(|| before.cloned()).unwrap_or_default()
        })
    }

    /// Largeur minimale de l'axe, en CSS.
    pub fn min_width(self) -> String {
        format!("min-width:{}rem", num(self.width.get()))
    }
}

/// Barre horizontale épinglée au bas d'un panneau.
fn horizontal_bar() -> impl IntoView {
    view! {
        <ScrollBar
            orientation=Orientation::Horizontal
            class="bg-background border-t-border! end-0! z-40 h-4! rounded-none py-1"
        />
    }
}

/// Partie défilante d'un panneau : des barres dessinées par la page, ou celles du navigateur.
#[derive(Clone, Copy)]
struct Pane {
    native: bool,
    native_class: &'static str,
    class: &'static str,
    content_class: Option<&'static str>,
}

impl Pane {
    fn view(self, content: impl FnOnce(Slot) -> AnyView + Send + 'static) -> AnyView {
        if self.native {
            let viewport = Slot::new();
            return view! {
                <div
                    data-slot="scroll-area-viewport"
                    data-gantt-native-scroll=""
                    class=self.native_class
                    {..viewport.capture()}
                >
                    {content(viewport)}
                </div>
            }
            .into_any();
        }
        view! {
            <ScrollArea class=self.class>
                {scroll_content(
                    self.content_class,
                    Box::new(move || content(expect_context::<Area>().viewport)),
                )}
                {horizontal_bar()}
            </ScrollArea>
        }
        .into_any()
    }
}

/// Bande réservée à la barre horizontale, même quand elle est absente : les deux panneaux finissent au même niveau.
fn rail(native: Memo<bool>, slot: &'static str) -> impl IntoView {
    move || {
        (!native.get()).then(|| {
            view! {
                <div
                    aria-hidden="true"
                    data-slot=slot
                    class="bg-background border-t-border pointer-events-none absolute inset-x-0 bottom-0 h-4 border-t"
                ></div>
            }
        })
    }
}

/// Corps du Gantt : l'arbre des lignes et l'axe du temps.
#[component]
pub fn GanttView(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let Board { look, rules, parts, .. } = board;
    let wanted = RwSignal::new(look.tree_panel.get_untracked().width);
    let container = RwSignal::new(0.0);
    // Largeur pendant qu'on tire la séparation : elle ne relance la mise en page qu'au relâchement.
    let live = RwSignal::new(None::<f64>);
    let sheet = Sheet::new(board, wanted, container);
    let travel = sheet.travel;
    travel.watch();
    link_hover(parts.body);
    Effect::new(move |_| {
        let Some(body) = parts.body.get() else { return };
        container.set(f64::from(body.client_width()));
        let el = body.clone();
        observe_size(&body, move || {
            container.try_set(f64::from(el.client_width()));
        });
    });
    // Un geste mesure l'axe et les lignes une fois pour toutes : il s'arrête si elles changent.
    Effect::new(move |before: Option<_>| {
        let now =
            (board.zoomed(), board.scale.get(), board.range.get().0, sheet.tree_width.get(), sheet.rows.with(Vec::len));
        if before.is_some_and(|before| before != now) {
            board.gestures.cancel();
        }
        now
    });

    let native = Memo::new(move |_| look.native_scroll.get());
    // Reconstruits à chaque échelle : le contenu change de fond en comble.
    let shape = Memo::new(move |_| (board.scale.get(), native.get()));
    let tree_pane = move || {
        let pane = Pane {
            native: shape.get().1,
            native_class: "h-full overflow-x-auto overflow-y-hidden overscroll-contain",
            class: "h-full [&>[data-orientation=vertical]]:hidden",
            content_class: None,
        };
        pane.view(move |viewport| {
            travel.follow_tree(viewport);
            tree(sheet, native)
        })
    };
    let timeline_pane = move || {
        let pane = Pane {
            native: shape.get().1,
            native_class: "h-full overflow-auto overscroll-contain",
            class: "h-full [&>[data-orientation=vertical]]:top-[65px]! [&>[data-orientation=vertical]]:bottom-4! [&>[data-orientation=vertical]]:h-auto!",
            content_class: Some("flex min-h-full flex-col"),
        };
        pane.view(move |viewport| {
            travel.follow_timeline(viewport);
            timeline(sheet, native)
        })
    };

    let render = render
        .unwrap_or_else(As::div)
        .slot("gantt-view")
        .base(Signal::stored("flex min-h-0 flex-1 flex-col overflow-hidden".to_string()))
        .class(own_class(class))
        .attrs([
            ("data-scale", Signal::derive(move || Some(board.scale.get().as_str().to_string()))),
            ("aria-busy", truthy(move || rules.loading.get())),
        ]);
    let inside = move || {
        view! {
            <div class="relative flex min-h-0 flex-1" {..parts.body.capture()}>
                <div
                    data-slot="gantt-tree-pane"
                    class="relative h-full shrink-0"
                    style=move || format!("width:{}px", num(live.get().unwrap_or_else(|| sheet.tree_width.get())))
                    {..parts.tree_pane.capture()}
                >
                    {tree_pane}
                    {rail(native, "gantt-tree-scrollbar-rail")}
                    {move || sheet.reorder.get().map(insertion_mark)}
                </div>
                {move || {
                    if look.tree_panel.get().resizable {
                        splitter(sheet, wanted, container, live).into_any()
                    } else {
                        view! { <div aria-hidden="true" class="bg-border w-px shrink-0"></div> }.into_any()
                    }
                }}
                <div
                    data-slot="gantt-timeline-pane"
                    class="relative h-full min-w-0 flex-1"
                    on:pointerdown=move |ev| travel.pressed(&ev)
                    {..parts.timeline_pane.capture()}
                >
                    {move || look.zoom_control.get().then(|| zoom_buttons(sheet))}
                    {timeline_pane}
                    {rail(native, "gantt-timeline-scrollbar-rail")}
                    {move || look.offscreen_indicators.get().then(|| chips(sheet))}
                </div>
                {move || {
                    rules
                        .loading
                        .get()
                        .then(|| {
                            view! {
                                <div
                                    data-slot="gantt-loading"
                                    class="bg-background/60 absolute inset-0 z-50 flex items-center justify-center"
                                >
                                    <span class="text-muted-foreground animate-pulse text-sm">
                                        {move || rules.labels.get().loading}
                                    </span>
                                </div>
                            }
                        })
                }}
                {custom_follower(board)}
            </div>
        }
        .into_any()
    };
    render.view(Some(Box::new(inside)))
}

/// Endroit où la ligne tenue va se placer.
fn insertion_mark(reorder: Reorder) -> impl IntoView {
    let Reorder { top, valid, .. } = reorder;
    view! {
        <div
            data-slot="gantt-reorder-indicator"
            data-invalid=(!valid).then_some("true")
            class="pointer-events-none absolute inset-x-0 flex items-center"
            style=format!("top:{}px;z-index:110", num(top - 4.0))
        >
            <span class=cn!(
                "ms-0.5 size-0 shrink-0 border-y-4 border-s-8 border-y-transparent",
                if valid { "border-s-primary" } else { "border-s-destructive" }
            )></span>
            <span class=cn!("h-px min-w-0 flex-1", if valid { "bg-primary" } else { "bg-destructive" })></span>
        </div>
    }
}

/// Contenu que l'appelant fait suivre au pointeur pendant un geste.
fn custom_follower(board: Board) -> impl IntoView {
    let render = board.render;
    // Le geste déplace cet élément lui-même : il reste en place tant que le geste dure.
    let kind = Memo::new(move |_| board.drag.with(|drag| drag.as_ref().map(|drag| drag.source)));
    move || {
        let source = kind.get()?;
        let moves = source == UpdateSource::Drag;
        let show = if moves { render.drag_preview } else { render.resize_indicator }?;
        let slot = if gesture_name(source) == "move" { "gantt-drag-overlay" } else { "gantt-resize-indicator" };
        let content = move || board.drag.get().map(|drag: GanttDrag| show.run(drag));
        Some(view! {
            <div
                data-slot=slot
                data-custom=""
                class="pointer-events-none fixed top-0 left-0 z-100 will-change-transform"
                style="visibility:hidden"
                {..board.parts.preview.capture()}
            >
                {content}
            </div>
        })
    }
}

/// Séparation entre l'arbre et l'axe. Un double clic rend à l'arbre sa largeur de départ.
fn splitter(
    sheet: Sheet,
    wanted: RwSignal<f64>,
    container: RwSignal<f64>,
    live: RwSignal<Option<f64>>,
) -> impl IntoView {
    let Sheet { board, travel, tree_width, .. } = sheet;
    let Board { look, rules, on, .. } = board;
    let panel = move || look.tree_panel.get_untracked();
    let element = Slot::new();
    let rtl = move || element.peek().is_some_and(|el| is_rtl(&el));
    let choose = move |width: f64| {
        wanted.set(width);
        if let Some(changed) = on.tree_width_change {
            changed.run(width);
        }
    };
    let pressed = move |ev: PointerEvent| {
        if ev.button() != 0 {
            return;
        }
        ev.prevent_default();
        let (same, from, start) = (ev.pointer_id(), ev.client_x(), tree_width.get_untracked());
        let direction = if rtl() { -1.0 } else { 1.0 };
        live.set(Some(start));
        hold_cursor(Some("col-resize"));
        let moved = move |ev: PointerEvent| {
            if ev.pointer_id() == same {
                let width = bounded(start + f64::from(ev.client_x() - from) * direction, panel());
                live.set(Some(fitted(width, panel(), look.metrics.get_untracked(), container.get_untracked())));
            }
        };
        let ended = move || {
            travel.release();
            hold_cursor(None);
            let width = live.get_untracked();
            live.set(None);
            if let Some(width) = width.filter(|width| *width != start) {
                choose(width);
            }
        };
        travel.press(same, moved, ended);
    };
    let keyed = move |ev: KeyboardEvent| {
        let delta = match ev.key().as_str() {
            "ArrowLeft" => -16.0,
            "ArrowRight" => 16.0,
            _ => return,
        };
        ev.prevent_default();
        let delta = if rtl() { -delta } else { delta };
        choose(bounded(tree_width.get_untracked() + delta, panel()));
    };
    let rounded = |value: f64| num((value + 0.5).floor());
    view! {
        <div
            role="separator"
            aria-orientation="vertical"
            aria-label=move || rules.labels.get().resize_panel
            aria-valuenow=move || rounded(tree_width.get())
            aria-valuemin=move || rounded(look.tree_panel.get().min_width.min(tree_width.get()))
            aria-valuemax=move || rounded(look.tree_panel.get().max_width.max(tree_width.get()))
            tabindex="0"
            data-slot="gantt-splitter"
            data-resizing=move || live.get().map(|_| "")
            class="group/gantt-splitter bg-border hover:bg-primary/60 data-resizing:bg-primary relative z-30 w-px shrink-0 cursor-col-resize touch-none outline-none focus-visible:ring-ring/50 focus-visible:ring-2 after:absolute after:inset-y-0 after:-start-1 after:-end-1"
            on:pointerdown=pressed
            on:dblclick=move |_| choose(panel().width)
            {..element.capture()}
            on:keydown=keyed
        >
            <span
                aria-hidden="true"
                data-slot="gantt-splitter-grip"
                class="bg-primary/60 group-data-resizing/gantt-splitter:bg-primary absolute top-1/2 left-1/2 h-6 w-0.75 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-opacity duration-150 group-hover/gantt-splitter:opacity-100 group-focus-visible/gantt-splitter:opacity-100 group-data-resizing/gantt-splitter:opacity-100"
            ></span>
        </div>
    }
}

/// Boutons du zoom. À la limite, ils restent survolables et le disent.
fn zoom_buttons(sheet: Sheet) -> impl IntoView {
    const COMMON: &str = "text-muted-foreground hover:text-foreground size-5! aria-disabled:cursor-not-allowed aria-disabled:opacity-50 aria-disabled:hover:bg-transparent";
    let Sheet { board, travel, .. } = sheet;
    let labels = board.rules.labels;
    let button = move |steps: f64, name: Signal<String>, class: &'static str| {
        let blocked = Memo::new(move |_| {
            let (zoom, range) = (board.zoomed(), board.look.zoom_range.get());
            if steps > 0.0 { zoom >= range.max - 1e-9 } else { zoom <= range.min + 1e-9 }
        });
        let blocked_text: Text = truthy(move || blocked.get());
        let render = button_as(ButtonVariant::Ghost, ButtonSize::IconXs)
            .class(Signal::stored(cn!(COMMON, class)))
            .attrs([("aria-label", Signal::derive(move || Some(name.get()))), ("aria-disabled", blocked_text)])
            .on_click(move || {
                if !blocked.get_untracked() {
                    travel.zoom_by(steps);
                }
            });
        let icon = if steps > 0.0 { lucide::PLUS_ICON } else { lucide::MINUS_ICON };
        view! {
            <Tooltip>
                <TooltipTrigger render=render>
                    <Icon icon=icon class="size-3" />
                </TooltipTrigger>
                <TooltipContent side=Side::Left>{move || name.get()}</TooltipContent>
            </Tooltip>
        }
    };
    let zoom_in = Signal::derive(move || labels.get().zoom_in.to_string());
    let zoom_out = Signal::derive(move || labels.get().zoom_out.to_string());
    view! {
        <div
            data-slot="gantt-zoom"
            class="bg-background absolute end-[calc(0.75rem+var(--gantt-zoom-shift,0px))] bottom-5 z-40 flex flex-col rounded-md border shadow-sm transition-[inset-inline-end] duration-200"
        >
            <TooltipProvider delay=600.0 close_delay=0.0 timeout=300.0>
                {button(1.0, zoom_in, "rounded-b-none")}
                {button(-1.0, zoom_out, "rounded-t-none border-t")}
            </TooltipProvider>
        </div>
    }
}

/// Bouton discret de l'arbre, qui replie ou déplie une ligne.
pub(super) fn toggle_button(
    class: Signal<String>,
    expanded: Signal<bool>,
    name: Signal<String>,
    toggle: impl Fn() + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconXs
            class=class
            attr:aria-expanded=move || expanded.get().to_string()
            attr:aria-label=move || name.get()
            on:click=move |_| toggle()
        >
            {children()}
        </Button>
    }
}
