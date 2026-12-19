//! Axe du temps : son en-tête, son fond, les liens et les barres de chaque ligne.

use super::axis::{Stop, Unit};
use super::bar::{GanttBar, color_or_primary, gesture_name};
use super::gesture::Kind;
use super::layout::{GanttRow, RowBars, free_lane, link_paths, links};
use super::model::{GanttBarLabel, GanttLine, GanttScale, GanttScheduleMode, GanttSegment};
use super::nav::truthy;
use super::store::{Board, GanttBaseline, GanttRowBaseline, GanttSummary};
use super::travel::track_point;
use super::view::Sheet;
use crate::cn;
use crate::overlay::dom::{current_of, num, set_style, target_of};
use crate::schedule::{MomentRange, ScheduleSlot};
use leptos::prelude::*;
use leptos::web_sys::{MouseEvent, PointerEvent};
use std::sync::Arc;

/// Trait vertical en pointillés : une bordure de largeur nulle ne se dessine pas, d'où le dégradé.
const DASHED: &str = "absolute inset-y-0 w-px bg-[repeating-linear-gradient(to_bottom,var(--color-border)_0,var(--color-border)_3px,transparent_3px,transparent_6px)]";
const HATCHED: &str = "bg-muted/25 bg-[repeating-linear-gradient(135deg,transparent,transparent_5px,color-mix(in_oklab,var(--color-border)_35%,transparent)_5px,color-mix(in_oklab,var(--color-border)_35%,transparent)_6px)]";

const fn line_class(line: Option<GanttLine>) -> &'static str {
    match line {
        Some(GanttLine::Dashed) => DASHED,
        _ => "absolute inset-y-0 w-px bg-border",
    }
}

fn percent(fraction: f64) -> String {
    num(fraction * 100.0)
}

/// Style d'un élément qui occupe une partie de l'axe.
fn across(from: f64, width: f64) -> String {
    format!("inset-inline-start:{}%;width:{}%", percent(from), percent(width))
}

/// Place d'une période, ou celle d'un jalon : un carré de la hauteur d'une barre, centré sur son instant et retenu
/// dans la ligne.
fn placed(from: f64, to: f64, lane: f64, milestone: bool) -> String {
    if milestone {
        let (half, lane, from) = (num(lane / 2.0), num(lane), percent(from));
        return format!("inset-inline-start:clamp(0rem, {from}% - {half}rem, 100% - {lane}rem);width:{lane}rem");
    }
    format!("inset-inline-start:{}%;width:{}%", percent(from), num(((to - from) * 100.0).max(0.5)))
}

/// Traits verticaux entre les colonnes.
fn unit_lines(sheet: Sheet, line: Option<GanttLine>, hidden: bool) -> impl IntoView {
    let units = &sheet.axis.get().units;
    let line = |unit: &Unit| {
        view! {
            <span
                aria-hidden=hidden.then_some("true")
                data-slot="gantt-grid-line"
                data-axis="vertical"
                class=line_class(line)
                style=format!("inset-inline-start:calc({}% - 1px)", percent(unit.from))
            ></span>
        }
    };
    units.iter().skip(1).map(line).collect_view()
}

/// Place du présent sur l'axe, s'il y est.
fn now_at(board: Board) -> Memo<Option<f64>> {
    Memo::new(move |_| {
        let (range, now) = (board.range.get().0, board.now.get());
        (board.look.now_indicator.get() && range.contains(now))
            .then(|| (now - range.start) as f64 / range.length() as f64)
    })
}

pub(super) fn timeline(sheet: Sheet, native: Memo<bool>) -> AnyView {
    let Sheet { board, travel, rows, can_add, .. } = sheet;
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let no_resources = move || {
        let render = board.render.no_resources.get_value().filter(|_| is_empty.get())?;
        Some(view! {
            <div
                data-slot="gantt-no-resources"
                class="text-muted-foreground flex grow items-center justify-center p-6 text-sm"
            >
                {render.run()}
            </div>
        })
    };
    let spacer = move || {
        can_add.get().then(|| {
            view! {
                <div
                    aria-hidden="true"
                    data-slot="gantt-create-task-spacer"
                    class="h-10 border-b"
                    style=move || sheet.min_width()
                ></div>
            }
        })
    };
    view! {
        <div class=move || {
            cn!("flex min-h-full w-max min-w-full grow flex-col", if native.get() { "" } else { "pb-2.5" })
        }>
            {header(sheet)}
            <div
                class="relative flex min-h-0 grow flex-col"
                on:pointerdown=move |ev| untrack(|| travel.begin_pan(&ev))
            >
                {backdrop(sheet)}
                {dependencies(sheet)}
                <For
                    each=move || rows.get()
                    key=|row| row.resource.id.clone()
                    children=move |row| track_row(sheet, row)
                />
                {no_resources}
                {spacer}
            </div>
        </div>
    }
    .into_any()
}

/// En-tête sur deux rangs. Le tirer fait défiler l'axe.
fn header(sheet: Sheet) -> impl IntoView {
    let Sheet { board, travel, axis, .. } = sheet;
    let look = board.look;
    let groups = move || {
        let group = |group: &super::axis::Group| {
            view! {
                <div
                    data-slot="gantt-axis-group"
                    class="text-muted-foreground flex min-w-0 items-center ps-3 pe-2"
                    style=format!("flex:{} 0 0px", num(group.span))
                >
                    // Reste en vue tant que sa période l'est.
                    <span data-slot="gantt-axis-group-label" class="sticky start-3 max-w-full truncate">
                        {group.label.clone()}
                    </span>
                </div>
            }
        };
        axis.get().groups.iter().map(group).collect_view()
    };
    let boundaries = move || {
        let line = |at: &f64| {
            view! {
                <span
                    aria-hidden="true"
                    class="bg-border absolute inset-y-0 w-px"
                    style=format!("inset-inline-start:calc({}% - 1px)", percent(*at))
                ></span>
            }
        };
        axis.get().boundaries.iter().map(line).collect_view()
    };
    let off_days = move || {
        let class = cn!("absolute inset-y-0", look.off_days.get().class.unwrap_or("bg-muted/40"));
        let off = |unit: &Unit| view! { <span class=class.clone() style=across(unit.from, unit.width)></span> };
        axis.get().units.iter().filter(|unit| unit.is_off).map(off).collect_view()
    };
    let units = move || {
        let unit = |unit: &Unit| {
            let label = unit.label.clone();
            let label = if unit.is_today {
                view! { <span class="bg-primary/10 truncate rounded-full px-1.5 py-px">{label}</span> }.into_any()
            } else {
                label.into_any()
            };
            view! {
                <div
                    data-today=unit.is_today.then_some("true")
                    data-off=unit.is_off.then_some("true")
                    class=cn!(
                        "flex min-w-0 items-center justify-center truncate px-1.5 text-center text-muted-foreground",
                        if unit.is_today { "text-primary font-medium" } else { "" }
                    )
                    style=format!("flex:{} 0 0px", num(unit.weight))
                >
                    {label}
                </div>
            }
        };
        axis.get().units.iter().map(unit).collect_view()
    };
    let lines = move || {
        let line = look.lines.get().vertical;
        (line.is_some() || !axis.get().uniform).then(|| unit_lines(sheet, line, true))
    };
    let now = now_at(board);
    let range = move || board.range.get().0;
    view! {
        <div
            data-slot="gantt-timeline-header"
            class="bg-background sticky top-0 z-30 shrink-0 border-b"
            style=move || sheet.min_width()
            on:pointerdown=move |ev| untrack(|| travel.begin_pan(&ev))
        >
            <div class="relative h-8 border-b">
                <div class="flex h-full">{groups}</div>
                {boundaries}
            </div>
            <div
                data-gantt-axis=""
                data-gantt-range-start=move || range().start.millis().to_string()
                data-gantt-range-end=move || range().end.millis().to_string()
                data-gantt-snap=move || board.snap().to_string()
                class="relative h-8"
                {..board.parts.axis.capture()}
            >
                <div aria-hidden="true" class="absolute inset-0">{off_days}</div>
                <div class="flex h-full">{units}</div>
                {lines}
                {move || {
                    now.get()
                        .map(|at| {
                            view! {
                                <span
                                    aria-hidden="true"
                                    data-slot="gantt-now-dot"
                                    class="bg-destructive absolute -bottom-0.75 z-10 size-1.5 -translate-x-1/2 rounded-full"
                                    style=format!("inset-inline-start:{}%", percent(at))
                                ></span>
                            }
                        })
                }}
            </div>
        </div>
    }
}

/// Fond commun à toutes les lignes : jours non travaillés, aujourd'hui, colonnes et trait du présent.
fn backdrop(sheet: Sheet) -> impl IntoView {
    let Sheet { board, axis, .. } = sheet;
    let look = board.look;
    let washes = move || {
        let off_class = cn!("absolute inset-y-0", look.off_days.get().class.unwrap_or(HATCHED));
        let shows_today = board.scale.get() != GanttScale::Day;
        let wash = |unit: &Unit| {
            let place = across(unit.from, unit.width);
            view! {
                <span class="contents">
                    {unit
                        .is_off
                        .then(|| view! { <span data-off="" class=off_class.clone() style=place.clone()></span> })}
                    {(unit.is_today && shows_today)
                        .then(|| {
                            view! { <span data-today="" class="bg-primary/5 absolute inset-y-0" style=place></span> }
                        })}
                </span>
            }
        };
        axis.get().units.iter().map(wash).collect_view()
    };
    let lines = move || look.lines.get().vertical.map(|line| unit_lines(sheet, Some(line), false));
    let now = now_at(board);
    view! {
        <div
            aria-hidden="true"
            data-slot="gantt-timeline-backdrop"
            class="pointer-events-none absolute inset-0"
        >
            {washes}
            {lines}
            {move || {
                now.get()
                    .map(|at| {
                        view! {
                            <div
                                data-slot="gantt-now-indicator"
                                class="from-destructive/80 via-destructive/45 to-destructive/15 absolute inset-y-0 z-10 w-px bg-linear-to-b"
                                style=format!("inset-inline-start:{}%", percent(at))
                            ></div>
                        }
                    })
            }}
        </div>
    }
}

/// Flèches entre évènements, sous les barres. Pendant un geste, celles de la barre tenue la suivent.
fn dependencies(sheet: Sheet) -> impl IntoView {
    let Sheet { board, rows, bars, heights, width, .. } = sheet;
    let found = Memo::new(move |_| {
        if !board.look.dependency_lines.get() {
            return (Vec::new(), 0.0);
        }
        let length = board.range.get().0.length();
        rows.with(|rows| bars.with(|bars| links(rows, bars, heights.get(), length, width.get())))
    });
    let is_empty = Memo::new(move |_| found.with(|(links, _)| links.is_empty()));
    let dragged = Memo::new(move |_| {
        board.drag.with(|drag| drag.as_ref().map(|drag| (drag.occurrence.event.id.clone(), drag.start, drag.end)))
    });
    let arrows = move || {
        let range = board.range.get().0;
        let x = |at: crate::Moment| {
            (at - range.start).clamp(0, range.length()) as f64 / range.length() as f64 * width.get()
        };
        let dragged = dragged.get();
        let arrow = |link: super::layout::Link| {
            let (mut from, mut to) = (link.from, link.to);
            let mut moves = false;
            if let Some((id, start, end)) = &dragged {
                if link.from_id == *id {
                    (from.0, moves) = (x(*end), true);
                }
                if link.to_id == *id {
                    (to.0, moves) = (x(*start), true);
                }
            }
            let (line, head) = link_paths(from, to, heights.get());
            view! {
                <g
                    data-slot="gantt-dependency"
                    data-dragging=moves.then_some("true")
                    class=moves.then_some("opacity-50")
                >
                    <path
                        d=line
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.5"
                        vector-effect="non-scaling-stroke"
                    ></path>
                    <path d=head fill="currentColor"></path>
                </g>
            }
        };
        found.get().0.into_iter().map(arrow).collect_view()
    };
    let height = move || num(found.with(|(_, height)| *height));
    move || {
        (!is_empty.get()).then(|| {
            view! {
                <svg
                    aria-hidden="true"
                    data-slot="gantt-dependencies"
                    class=move || {
                        cn!(
                            "text-muted-foreground/70 pointer-events-none absolute start-0 top-0 w-full overflow-visible rtl:-scale-x-100",
                            board.look.dependency_class.get().unwrap_or_default()
                        )
                    }
                    style=move || format!("height:{}rem", height())
                    viewBox=move || format!("0 0 {} {}", num(width.get()), height())
                    preserveAspectRatio="none"
                >
                    {arrows}
                </svg>
            }
        })
    }
}

// ------------------------------------------------------------------ lignes

/// Repère de dépôt de la barre tenue.
#[derive(Clone, Debug, PartialEq)]
struct Ghost {
    from: f64,
    to: f64,
    color: String,
    valid: bool,
    title: String,
    kind: &'static str,
    key: String,
    milestone: bool,
}

/// Une ligne de l'axe.
#[derive(Clone, Copy)]
struct Track {
    sheet: Sheet,
    id: StoredValue<String>,
    row: Memo<GanttRow>,
    bars: Memo<Arc<RowBars>>,
    /// Créneau proposé sous le pointeur.
    hint: RwSignal<Option<Stop>>,
    schedulable: Memo<bool>,
}

impl Track {
    fn fraction(self, at: crate::Moment) -> f64 {
        let range = self.sheet.board.range.get().0;
        (at - range.start).clamp(0, range.length()) as f64 / range.length() as f64
    }

    fn slot(self, stop: Stop) -> ScheduleSlot {
        ScheduleSlot { start: stop.start, end: stop.end, all_day: false, resource_id: Some(self.id.get_value()) }
    }

    /// Créneau libre sous le pointeur, si l'appelant l'accepte.
    fn stop_at(self, ev: &MouseEvent) -> Option<(Stop, f64)> {
        let (fraction, offset) = track_point(&current_of(ev)?, f64::from(ev.client_x()));
        let stop = self.sheet.axis.with_untracked(|axis| axis.stop(fraction))?;
        self.sheet.board.can_select(&self.slot(stop)).then_some((stop, offset))
    }

    fn can_schedule(self) -> bool {
        self.schedulable.get() && self.sheet.board.interactions.get().select_slot
    }

    fn create(self, stop: Stop, ev: MouseEvent) {
        let on = self.sheet.board.on;
        if let Some(click) = on.slot_click {
            click.run((self.slot(stop), ev));
        } else if let Some(select) = on.select_slot {
            select.run(self.slot(stop));
        }
        self.hint.set(None);
    }

    /// Avec `drag_create`, l'appui sur une place libre trace un créneau. Refusé, il fait défiler l'axe.
    fn pressed(self, ev: &PointerEvent) {
        let board = self.sheet.board;
        let bare = target_of(ev).is_some_and(|target| {
            current_of(ev).is_some_and(|row| *row == target)
                || target.closest("[data-slot=gantt-schedule-hint]").ok().flatten().is_some()
        });
        if !board.look.drag_create.get()
            || ev.button() != 0
            || !self.can_schedule()
            || !bare
            || board.on.select_slot.is_none()
            || self.stop_at(ev).is_none()
        {
            return;
        }
        ev.stop_propagation();
        board.begin(Kind::Create, ev, None, Some(self.id.get_value()));
    }

    fn hovered(self, ev: &PointerEvent) {
        let board = self.sheet.board;
        let creates = board.on.select_slot.is_some() || board.on.slot_click.is_some();
        let offered = board.look.schedule_hint.get()
            && creates
            && self.can_schedule()
            && !self.sheet.travel.panning.get()
            && ev.pointer_type() == "mouse"
            && !board.is_busy();
        let row = current_of(ev);
        let bare = target_of(ev).is_some_and(|target| row.as_ref().is_some_and(|row| **row == target));
        let next = if offered && bare { self.stop_at(ev) } else { None };
        // Le repère suit le pointeur en continu : sa position s'écrit sans passer par l'état.
        if let (Some(row), Some((_, offset))) = (row, next) {
            set_style(&row, "--gantt-hint-x", Some(&format!("{}px", num(offset))));
        }
        let next = next.map(|(stop, _)| stop);
        if self.hint.get().map(|stop| stop.index) != next.map(|stop| stop.index) {
            self.hint.set(next);
        }
    }

    /// Un appui qui n'a pas bougé crée aussi un créneau, là où il est.
    fn clicked(self, ev: MouseEvent) {
        let board = self.sheet.board;
        let bare = target_of(&ev).is_some_and(|target| current_of(&ev).is_some_and(|row| *row == target));
        if !board.look.drag_create.get() || !bare || !self.can_schedule() || board.gestures.just_ended() {
            return;
        }
        if let Some((stop, _)) = self.stop_at(&ev) {
            self.create(stop, ev);
        }
    }
}

fn track_row(sheet: Sheet, first: GanttRow) -> AnyView {
    let Sheet { board, heights, .. } = sheet;
    let look = board.look;
    let id = first.resource.id.clone();
    let row = sheet.row(first);
    let track = Track {
        sheet,
        id: StoredValue::new(id.clone()),
        row,
        bars: sheet.bars_of(id.clone()),
        hint: RwSignal::new(None),
        schedulable: Memo::new(move |_| !row.with(|row| row.is_group) || look.parent_scheduling.get()),
    };
    let bars = track.bars;
    let selected = Memo::new(move |_| track.id.with_value(|id| board.selected_rows.get().contains(id)));
    let is_first = Memo::new(move |_| {
        sheet.rows.with(|rows| rows.first().is_some_and(|row| track.id.with_value(|id| row.resource.id == *id)))
    });
    let ghost = Memo::new(move |_| {
        let drag = board.drag.get()?;
        let one = drag.occurrence;
        track.id.with_value(|id| one.event.resource_id.as_ref() == Some(id)).then(|| Ghost {
            from: track.fraction(drag.start),
            to: track.fraction(drag.end),
            color: color_or_primary(one.event.color.as_deref()),
            valid: drag.valid,
            title: one.event.title.clone(),
            kind: gesture_name(drag.source),
            key: one.key,
            milestone: drag.start == drag.end,
        })
    });
    let target = Memo::new(move |_| ghost.with(|ghost| ghost.as_ref().map(|ghost| ghost.valid)));
    let draft = Memo::new(move |_| {
        let draft = board.draft.get()?;
        track
            .id
            .with_value(|id| draft.resource_id.as_ref() == Some(id))
            .then(|| MomentRange::new(draft.start, draft.end))
    });
    // Piste libre à l'heure survolée. Sans piste libre, rien à proposer.
    let offer = Memo::new(move |_| {
        let stop = track.hint.get()?;
        let free = bars.with(|bars| {
            let lane = free_lane(&bars.segments, MomentRange::new(stop.start, stop.end));
            (lane < bars.lanes).then_some(if bars.mode == GanttScheduleMode::Single { 0 } else { lane })
        })?;
        (!board.is_busy() && !sheet.travel.panning.get()).then_some((stop, free))
    });
    let offered = Memo::new(move |_| offer.get().is_some());

    let extent = move |read: fn(&super::layout::Extent) -> Option<String>| {
        move || bars.with(|bars| bars.extent.as_ref().and_then(read))
    };
    let class = move || {
        let border = look.lines.get().horizontal;
        cn!(
            "data-hover:bg-muted/30 data-selected:bg-primary/5 data-selected:data-hover:bg-primary/5 relative w-full min-w-0",
            if offered.get() { "cursor-crosshair" } else { "" },
            if border.is_some() { "border-b" } else { "" },
            if border == Some(GanttLine::Dashed) { "border-dashed" } else { "" },
            match target.get() {
                Some(true) => "bg-muted/40",
                Some(false) => "bg-destructive/10",
                None => "",
            }
        )
    };
    let segments = move || {
        bars.with(|bars| {
            let shown = |one: &&GanttSegment| one.to > one.from || one.occurrence.is_milestone();
            bars.segments.iter().filter(shown).map(|one| one.occurrence.key.clone()).collect::<Vec<_>>()
        })
    };
    view! {
        <div
            data-gantt-row=""
            data-gantt-resource=id.clone()
            data-gantt-row-id=id
            data-gantt-row-static=truthy(move || !track.schedulable.get())
            data-gantt-bar-min=extent(|extent| Some(num(extent.from)))
            data-gantt-bar-max=extent(|extent| Some(num(extent.to)))
            data-gantt-bar-color=extent(|extent| extent.color.clone())
            data-gantt-bar-label=extent(|extent| Some(extent.label.clone()))
            data-gantt-bar-start-ms=extent(|extent| Some(num(extent.start)))
            data-drop-target=move || target.get().map(|valid| if valid { "valid" } else { "invalid" })
            data-selected=truthy(move || selected.get())
            class=class
            style=move || format!("height:{}rem;{}", num(bars.get().height), sheet.min_width())
            on:pointerdown=move |ev| untrack(|| track.pressed(&ev))
            on:pointermove=move |ev| untrack(|| track.hovered(&ev))
            on:pointerleave=move |_| {
                if track.hint.get_untracked().is_some() {
                    track.hint.set(None);
                }
            }
            on:click=move |ev| untrack(|| track.clicked(ev))
        >
            // Le navigateur ne dessine pas cette couche tant que la ligne est hors de vue.
            <div class="pointer-events-none absolute inset-0" style="content-visibility:auto">
                {move || row_plan(track)}
                {move || plans(track)}
                <For each=segments key=|key| key.clone() children=move |key| segment(track, ghost, key) />
                {move || summary(track)}
                {move || ghost.get().map(|ghost| drop_mark(track, ghost))}
                {move || {
                    draft
                        .get()
                        .map(|draft| {
                            let top = draft_top(track);
                            let place = placed(track.fraction(draft.start), track.fraction(draft.end), 0.0, false);
                            view! {
                                <div
                                    data-slot="gantt-slot-draft"
                                    data-lane=bars.get().draft.unwrap_or(0).to_string()
                                    class="border-primary bg-background pointer-events-none absolute z-40 overflow-hidden rounded-sm border border-dashed"
                                    style=format!(
                                        "{place};top:{}rem;height:{}rem",
                                        num(top),
                                        num(heights.get().lane),
                                    )
                                >
                                    <span aria-hidden="true" class="bg-primary/15 absolute inset-0"></span>
                                </div>
                            }
                        })
                }}
            </div>
            {move || draft.get().map(|draft| draft_label(track, draft))}
            {move || offer.get().map(|(stop, lane)| hint(track, stop, lane, is_first.get()))}
        </div>
    }
    .into_any()
}

/// Haut du créneau en cours de tracé.
fn draft_top(track: Track) -> f64 {
    let (bars, heights) = (track.bars.get(), track.sheet.heights.get());
    heights.top(bars.offset, bars.draft.unwrap_or(0)).min((bars.height - heights.lane).max(0.0))
}

/// Horaires du créneau qu'on trace, après lui : au-dessus, ils cacheraient ce qui est déjà pris.
fn draft_label(track: Track, draft: MomentRange) -> impl IntoView {
    let board = track.sheet.board;
    let style = format!(
        "inset-inline-start:{}%;top:{}rem;height:{}rem",
        percent(track.fraction(draft.end)),
        num(draft_top(track)),
        num(track.sheet.heights.get().lane)
    );
    view! {
        <div data-slot="gantt-slot-draft-label" class="pointer-events-none absolute z-40" style=style>
            <span class="bg-foreground text-background absolute start-full top-1/2 ms-2 inline-flex w-max -translate-y-1/2 items-center rounded-md px-2 py-1 text-xs font-medium whitespace-nowrap">
                {board.event_time(draft, false)}
                <span
                    aria-hidden="true"
                    class="bg-foreground absolute start-0 top-1/2 size-1.5 -translate-x-1/2 -translate-y-1/2 rotate-45 rounded-[1px]"
                ></span>
            </span>
        </div>
    }
}

/// Repère du créneau proposé, sur la piste où il se poserait.
fn hint(track: Track, stop: Stop, lane: usize, is_first: bool) -> impl IntoView {
    let board = track.sheet.board;
    let (bars, heights) = (track.bars.get(), track.sheet.heights.get());
    let half = heights.lane / 2.0;
    let top = (heights.top(bars.offset, lane) + half).min((bars.height - half).max(half));
    let content = match board.render.schedule_hint {
        Some(render) => render.run(track.slot(stop)),
        None => {
            let labels = board.rules.labels.get();
            let label = if board.look.drag_create.get() { labels.schedule_hint_drag } else { labels.schedule_hint };
            view! {
                // Transparent au pointeur : le clic va à ce qui est dessous. Il reste utilisable au clavier.
                <button
                    type="button"
                    data-slot="gantt-schedule-hint-tile"
                    aria-label=label
                    class="border-primary ring-background/80 pointer-events-none block size-5 rounded-full border-2 bg-transparent ring-1"
                    on:pointerdown=move |ev| {
                        if !board.look.drag_create.get_untracked() {
                            ev.stop_propagation();
                        }
                    }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        if !board.gestures.just_ended() {
                            untrack(|| track.create(stop, ev));
                        }
                    }
                ></button>
                <span
                    data-slot="gantt-schedule-hint-bubble"
                    class=cn!(
                        "bg-foreground text-background absolute start-1/2 inline-flex w-max -translate-x-1/2 items-center rounded-md px-2 py-1 text-xs font-medium whitespace-nowrap",
                        if is_first { "top-full mt-2" } else { "bottom-full mb-2" }
                    )
                >
                    {label}
                    <span
                        aria-hidden="true"
                        class=cn!(
                            "bg-foreground absolute start-1/2 size-2.5 -translate-x-1/2 rotate-45 rounded-[2px]",
                            if is_first { "-top-1" } else { "-bottom-1" }
                        )
                    ></span>
                </span>
            }
            .into_any()
        }
    };
    view! {
        <div
            data-slot="gantt-schedule-hint"
            class="pointer-events-none absolute z-30 -translate-x-1/2 -translate-y-1/2 rtl:translate-x-1/2"
            style=format!("inset-inline-start:var(--gantt-hint-x, 50%);top:{}rem", num(top))
        >
            {content}
        </div>
    }
}

// ------------------------------------------------------------------ contenu d'une ligne

/// Période prévue de la ligne, derrière toutes ses pistes.
fn row_plan(track: Track) -> Option<impl IntoView> {
    let Sheet { board, heights, .. } = track.sheet;
    let (bars, heights) = (track.bars.get(), heights.get());
    let found = bars.plan?;
    let resource = track.row.get().resource;
    let milestone = found.plan.start == found.plan.end;
    let color = color_or_primary(resource.color.as_deref());
    let content = match board.render.row_baseline {
        Some(render) => render.run(GanttRowBaseline { resource, plan: found.plan, variance: found.variance }),
        None if milestone => view! {
            <span class="size-2.5 rotate-45 rounded-[2px] border border-(--gantt-event-color)/60 bg-(--gantt-event-color)/15"></span>
        }
        .into_any(),
        None => view! {
            <span class="relative block h-full w-full rounded-sm border border-(--gantt-event-color)/25 bg-(--gantt-event-color)/6"></span>
        }
        .into_any(),
    };
    Some(view! {
        <div
            data-slot="gantt-row-baseline"
            data-milestone=milestone.then_some("true")
            data-variance=found.variance.map(|variance| variance.as_str())
            aria-hidden="true"
            class=cn!(
                "absolute",
                if milestone { "flex items-center justify-center" } else { "px-px" },
                board.look.baseline_class.get().unwrap_or_default()
            )
            style=format!(
                "--gantt-event-color:{color};{};top:{}rem;height:{}rem",
                placed(found.from, found.to, heights.lane, milestone),
                num(bars.offset),
                num(heights.stack(bars.lanes)),
            )
        >
            {content}
        </div>
    })
}

/// Périodes prévues des évènements, sous leurs barres.
fn plans(track: Track) -> impl IntoView {
    let Sheet { board, heights, .. } = track.sheet;
    let (bars, heights) = (track.bars.get(), heights.get());
    let class = board.look.baseline_class.get().unwrap_or_default();
    let plan = |planned: &super::layout::Planned| {
        let super::layout::Planned { event, plan, from, to, lane, variance } = planned.clone();
        let milestone = plan.start == plan.end;
        let color = color_or_primary(event.color.as_deref());
        let content = match board.render.baseline {
            Some(render) => render.run(GanttBaseline { event, plan, variance }),
            None if milestone => view! {
                <span class="size-2 rotate-45 rounded-[2px] border border-(--gantt-event-color)/60 bg-(--gantt-event-color)/15"></span>
            }
            .into_any(),
            None => view! {
                <span class="relative block h-full w-full rounded-sm border border-(--gantt-event-color)/40 bg-(--gantt-event-color)/10"></span>
            }
            .into_any(),
        };
        view! {
            <div
                data-slot="gantt-baseline"
                data-milestone=milestone.then_some("true")
                data-variance=variance.as_str()
                aria-hidden="true"
                class=cn!(
                    "absolute",
                    if milestone { "flex items-center justify-center" } else { "px-px" },
                    class.clone()
                )
                style=format!(
                    "--gantt-event-color:{color};{};top:{}rem;height:{}rem",
                    placed(from, to, heights.lane, milestone),
                    num(heights.top(bars.offset, lane)),
                    num(heights.lane),
                )
            >
                {content}
            </div>
        }
    };
    bars.plans.iter().map(plan).collect_view()
}

/// Titre d'une barre, dedans ou à côté.
#[derive(Clone, Copy, PartialEq)]
enum Label {
    Inside,
    After,
    Before,
}

fn segment(track: Track, ghost: Memo<Option<Ghost>>, key: String) -> impl IntoView {
    let Sheet { board, heights, width, sources, .. } = track.sheet;
    let Track { row, bars, .. } = track;
    let look = board.look;
    // Retirée, la barre garde sa dernière place le temps de disparaître.
    let own = key.clone();
    let found = Memo::new(move |before: Option<&(usize, GanttSegment)>| {
        let place = bars.with(|bars| {
            let mut all = bars.segments.iter().enumerate();
            all.find(|(_, one)| one.occurrence.key == own).map(|(index, one)| (index, one.clone()))
        });
        place.or_else(|| before.cloned()).expect("la barre fait partie de la ligne qui l'affiche")
    });
    let one = Signal::derive(move || found.get().1);
    let milestone = Memo::new(move |_| found.with(|(_, one)| one.occurrence.is_milestone()));
    let place = Memo::new(move |_| {
        let length = board.range.get().0.length() as f64;
        found.with(|(_, one)| (one.from as f64 / length, one.to as f64 / length))
    });
    let label = Memo::new(move |_| {
        let (from, to) = place.get();
        let outside = milestone.get()
            || match look.bar_label.get() {
                GanttBarLabel::Inside => false,
                GanttBarLabel::Outside => true,
                GanttBarLabel::Auto => (to - from) * width.get() < look.metrics.get().auto_label_min,
            };
        match (outside, to <= 0.92, from >= 0.08) {
            (false, ..) | (true, false, false) => Label::Inside,
            (true, true, _) => Label::After,
            (true, false, true) => Label::Before,
        }
    });
    let kind =
        Memo::new(move |_| ghost.with(|ghost| ghost.as_ref().filter(|ghost| ghost.key == key).map(|ghost| ghost.kind)));
    let style = move || {
        let (from, to) = place.get();
        let (index, one) = found.get();
        let (bars, heights) = (bars.get(), heights.get());
        // Sur une piste unique, c'est l'ordre des barres qui les garde toutes accessibles.
        let level = if bars.mode == GanttScheduleMode::Single { index } else { one.lane };
        let level = one.occurrence.event.z_index.unwrap_or(10 + level as i32);
        format!(
            "{};top:{}rem;height:{}rem;z-index:{level}",
            placed(from, to, heights.lane, milestone.get()),
            num(heights.top(bars.offset, one.lane)),
            num(heights.lane)
        )
    };
    let title = Signal::derive(move || row.with(|row| row.resource.title.clone()));
    view! {
        <div
            data-drag-kind=move || kind.get()
            data-milestone=truthy(move || milestone.get())
            data-lane=move || found.with(|(_, one)| one.lane).to_string()
            data-lane-count=move || bars.with(|bars| bars.lanes).to_string()
            class="group/gantt-seg pointer-events-auto absolute px-px data-[drag-kind=move]:opacity-0"
            style=style
        >
            <GanttBar
                class="h-full"
                segment=one
                label_outside=Signal::derive(move || label.get() != Label::Inside)
                row_title=title
            />
            {move || {
                let after = match label.get() {
                    Label::Inside => return None,
                    Label::After => true,
                    Label::Before => false,
                };
                let class = move || {
                    // Une flèche tourne juste après la barre : le titre lui laisse la place.
                    let leaves = found.with(|(_, one)| sources.with(|ids| ids.contains(&one.occurrence.event.id)));
                    cn!(
                        "text-foreground pointer-events-none absolute top-1/2 z-10 max-w-60 -translate-y-1/2 truncate font-medium",
                        "group-data-[drag-kind^=resize]/gantt-seg:opacity-0",
                        match (after, leaves) {
                            (true, true) => "start-full ms-4",
                            (true, false) => "start-full ms-2",
                            (false, _) => "end-full me-2",
                        }
                    )
                };
                Some(
                    view! {
                        <span
                            data-slot="gantt-bar-label"
                            data-placement=if after { "after" } else { "before" }
                            class=class
                        >
                            {move || found.with(|(_, one)| one.occurrence.event.title.clone())}
                        </span>
                    },
                )
            }}
        </div>
    }
}

/// Synthèse des barres contenues dans une ligne repliable.
fn summary(track: Track) -> Option<impl IntoView> {
    let board = track.sheet.board;
    let found = track.bars.get().summary?;
    let range = board.range.get().0;
    let at = |fraction: f64| range.start + (fraction * range.length() as f64) as i64;
    let content = match board.render.summary {
        Some(render) => render.run(GanttSummary {
            resource: track.row.get().resource,
            range: MomentRange::new(at(found.from), at(found.to)),
            progress: found.progress,
        }),
        None => view! {
            <span
                aria-hidden="true"
                class="bg-muted-foreground/50 absolute start-0 top-1/2 h-3 w-0.5 -translate-y-1/2 rounded-full"
            ></span>
            <span
                aria-hidden="true"
                class="bg-muted-foreground/50 absolute end-0 top-1/2 h-3 w-0.5 -translate-y-1/2 rounded-full"
            ></span>
            <div class="bg-muted-foreground/20 relative h-1.5 overflow-hidden rounded-full">
                {found
                    .progress
                    .map(|progress| {
                        view! {
                            <div
                                data-slot="gantt-summary-progress"
                                class="bg-muted-foreground/50 absolute inset-y-0 start-0 rounded-full"
                                style=format!("width:{}%", num(progress))
                            ></div>
                        }
                    })}
            </div>
            {found
                .progress
                .map(|progress| {
                    view! {
                        <span class="text-muted-foreground absolute start-full top-1/2 ms-2 -translate-y-1/2 whitespace-nowrap">
                            {num(progress)} "%"
                        </span>
                    }
                })}
        }
        .into_any(),
    };
    Some(view! {
        <div
            data-slot="gantt-summary"
            aria-hidden="true"
            class="pointer-events-none absolute top-1/2 -translate-y-1/2"
            style=placed(found.from, found.to, 0.0, false)
        >
            {content}
        </div>
    })
}

/// Place où la barre tenue va se poser, sur sa propre piste.
fn drop_mark(track: Track, ghost: Ghost) -> impl IntoView {
    let Sheet { board, heights, .. } = track.sheet;
    let (bars, heights) = (track.bars.get(), heights.get());
    let height = board.look.metrics.get().ghost_height;
    let Ghost { from, to, color, valid, title, kind, key, milestone } = ghost;
    let moves = kind == "move";
    let lane = bars.segments.iter().find(|one| one.occurrence.key == key).map_or(0, |one| one.lane);
    let top = heights.top(bars.offset, lane) + (heights.lane - height) / 2.0;
    view! {
        <div
            data-slot="gantt-drag-ghost"
            data-kind=kind
            data-milestone=milestone.then_some("true")
            data-drop-invalid=(!valid).then_some("true")
            class=cn!(
                "pointer-events-none absolute z-40 h-(--gantt-ghost-height) rounded-sm border border-dashed font-medium",
                match (valid, moves) {
                    (false, _) => "border-destructive bg-destructive/10 text-destructive",
                    (true, true) => "border-(--gantt-event-color)/50 bg-(--gantt-event-color)/8",
                    (true, false) => "text-foreground border-(--gantt-event-color)/70 bg-(--gantt-event-color)/22",
                },
                if milestone { "flex items-center justify-center rounded-none border-0 bg-transparent" } else { "" }
            )
            style=format!(
                "{};top:{}rem;--gantt-ghost-height:{}rem;--gantt-event-color:{color}",
                placed(from, to, heights.lane, milestone),
                num(top),
                num(height),
            )
        >
            {milestone
                .then(|| {
                    let class = cn!(
                        "size-2.5 rotate-45 rounded-[2px] border border-dashed",
                        if valid {
                            "border-(--gantt-event-color)/70 bg-(--gantt-event-color)/10"
                        } else {
                            "border-destructive bg-destructive/10"
                        }
                    );
                    view! { <span class=class></span> }
                })}
            {(!moves)
                .then(|| {
                    view! {
                        <span class="pointer-events-none absolute start-full top-1/2 ms-2 max-w-60 -translate-y-1/2 truncate whitespace-nowrap">
                            {title}
                        </span>
                    }
                })}
        </div>
    }
}
