//! Colonne d'un jour ou d'une ressource, graduée en heures, et case de ses journées entières.

use super::agenda::each_segment;
use super::chip::{Chip, color_var, draft, ghost_class, moved, truthy};
use super::gesture::Gesture;
use super::ghost::{DayLook, draft_on, drop_on, kind, preview};
use super::model::{CalendarView, EventCalendarSegment, Place, packed, snapped};
use super::month_cell::{click_slot, whole_day};
use super::store::{Board, EventCalendarDayBounds, EventCalendarDrag};
use crate::cn;
use crate::date::Date;
use crate::overlay::dom::{current_of, target_of};
use crate::schedule::{MomentRange, ScheduleSlot};
use leptos::prelude::*;
use leptos::web_sys::{Event, MouseEvent, PointerEvent};

/// Largeur laissée aux évènements. La bande qui reste au bord appartient à la colonne : on peut y tracer un créneau à
/// côté d'un évènement.
const TRACK: &str = "(100% - var(--ec-event-gutter, 0.75rem))";

/// Colonne d'un jour, ou d'une ressource pour ce jour.
#[derive(Clone, Copy)]
pub(super) struct Column {
    pub board: Board,
    pub view: CalendarView,
    pub day: Date,
    /// Identifiant et titre de la ressource.
    pub resource: Option<StoredValue<(String, String)>>,
    /// Première et dernière heures affichées.
    pub hours: Memo<(i64, i64)>,
    pub interval: Memo<i64>,
}

/// Vrai si l'évènement vise la case elle-même, pas un de ses enfants.
fn is_direct(ev: &Event) -> bool {
    target_of(ev).is_some_and(|target| current_of(ev).is_some_and(|el| *el == target))
}

/// Haut et hauteur d'un bloc, d'après ses minutes.
fn block(start: i64, end: i64, from: i64) -> String {
    let top = (start - from) as f64 / 60.0;
    let height = ((end - start) as f64 / 60.0).max(0.25);
    format!("top:calc(var(--ec-hour-height) * {top});height:calc(var(--ec-hour-height) * {height})")
}

impl Column {
    fn id(self) -> Option<String> {
        self.resource.map(|one| one.with_value(|(id, _)| id.clone()))
    }

    /// L'évènement est-il à cette ressource ? Toujours vrai sans ressource.
    fn owns(self, resource_id: Option<&str>) -> bool {
        self.resource.is_none_or(|one| one.with_value(|(id, _)| Some(id.as_str()) == resource_id))
    }

    /// Minutes affichées, la fin tenant compte d'un jour de 23 ou 25 heures.
    fn bounds(self) -> (i64, i64) {
        let (start, end) = self.hours.get();
        (start * 60, (end * 60).min(self.board.rules.zone.get().day_minutes(self.day)))
    }

    /// Minutes d'une période visibles dans la colonne.
    fn window(self, range: MomentRange) -> Option<(i64, i64)> {
        let midnight = self.board.rules.zone.get().midnight(self.day);
        let (first, last) = self.bounds();
        let start = range.start.minutes_since(midnight).max(first);
        let end = range.end.minutes_since(midnight).min(last);
        (end > start).then_some((start, end))
    }

    fn visible(self, segment: &EventCalendarSegment) -> Option<(i64, i64)> {
        let (first, last) = self.bounds();
        let (start, end) = (segment.start_minute().max(first), segment.end_minute().min(last));
        (end > first && start < last).then_some((start, end))
    }

    pub fn view(self) -> AnyView {
        let Self { board, day, resource, interval, .. } = self;
        let rules = board.rules;
        let look = DayLook::new(board, day);
        // Un évènement hors des heures affichées ne doit pas réserver de place à côté des autres.
        let timed = Memo::new(move |_| {
            let mut all = board.index.get().day(day).timed;
            let count = all.len();
            all.retain(|one| self.owns(one.occurrence.event.resource_id.as_deref()) && self.visible(one).is_some());
            if all.len() == count { all } else { packed(all) }
        });
        let ghost = Memo::new(move |_| {
            let drag = board.drag.get().filter(|drag| !drag.by_day)?;
            let target = drag.resource_id.as_deref().or(drag.occurrence.event.resource_id.as_deref());
            if !self.owns(target) {
                return None;
            }
            let window = self.window(drag.range())?;
            Some((drag, window))
        });
        let drafted = Memo::new(move |_| {
            let draft = board.draft.get().filter(|draft| !draft.all_day)?;
            if !self.owns(draft.resource_id.as_deref()) {
                return None;
            }
            let window = self.window(MomentRange::new(draft.start, draft.end))?;
            Some((draft, window))
        });
        let class = move || {
            cn!(
                "relative min-w-0 border-e last:border-e-0",
                look.off_class.get(),
                if look.is_today.get() { board.look.today_class.get().unwrap_or_default() } else { String::new() },
                board.day_class(day),
                board.class(|classes| classes.day_column)
            )
        };
        let style = move || {
            let (start, end) = self.bounds();
            let hours = (end - start).max(60) as f64 / 60.0;
            let step = interval.get() as f64 / 60.0;
            let before = format!("calc(var(--ec-hour-height) * {step} - var(--ec-slot-line-width, 1px))");
            let line = "var(--ec-slot-line-color, var(--color-border))";
            let lines = format!(
                "transparent, transparent {before}, {line} {before}, {line} calc(var(--ec-hour-height) * {step})"
            );
            format!(
                "height:calc(var(--ec-hour-height) * {hours});background-image:repeating-linear-gradient(to bottom, {lines})"
            )
        };
        let name = move || match resource {
            Some(resource) => resource.with_value(|(_, title)| title.clone()),
            None => day.format_in(rules.labels.get().day_name, rules.locale.get()),
        };
        let drop = move || {
            resource?;
            ghost.get().map(|(drag, _)| if drag.valid { "valid" } else { "invalid" })
        };
        let background = board.render.day_background.filter(|_| resource.is_none()).map(|render| {
            let content = move || {
                let (start, end) = self.bounds();
                render.run(EventCalendarDayBounds { day, start, end, total: rules.zone.get().day_minutes(day) })
            };
            view! { <div class="pointer-events-none absolute inset-0">{content}</div> }
        });
        view! {
            <div
                data-slot="event-calendar-day-column"
                data-today=truthy(move || look.is_today.get())
                data-off=look.is_off
                data-ec-day=move || rules.zone.get().midnight(day).millis().to_string()
                data-ec-bounds-start=move || self.bounds().0.to_string()
                data-ec-bounds-end=move || self.bounds().1.to_string()
                data-ec-resource=self.id()
                data-drop-target=drop
                role="group"
                aria-label=name
                class=class
                style=style
                on:pointerdown=move |ev: PointerEvent| {
                    if is_direct(&ev) {
                        board.begin(Gesture::Create(day, false), &ev);
                    }
                }
                on:click=move |ev: MouseEvent| {
                    if !is_direct(&ev) {
                        return;
                    }
                    if let Some(slot) = untrack(|| self.slot_at(&ev)) {
                        click_slot(board, slot, ev);
                    }
                }
            >
                {background}
                {each_segment(timed, move |segment| self.event(segment))}
                {move || ghost.get().map(|(drag, window)| self.ghost(&drag, window))}
                {move || drafted.get().map(|(slot, window)| self.draft(slot, window))}
            </div>
        }
        .into_any()
    }

    /// Créneau sous le pointeur, aligné sur la grille.
    fn slot_at(self, ev: &MouseEvent) -> Option<ScheduleSlot> {
        let rules = self.board.rules;
        let (first, last) = self.bounds();
        let rect = current_of(ev)?.get_bounding_client_rect();
        let minutes = (last - first).max(60) as f64;
        let at = first as f64 + (f64::from(ev.client_y()) - rect.top()) / rect.height() * minutes;
        let length = rules.slot.get();
        let start = snapped(at, rules.snap.get().max(1)).max(first).min(last - length);
        let start = rules.zone.get().midnight(self.day).add_minutes(start);
        Some(ScheduleSlot { start, end: start.add_minutes(length), all_day: false, resource_id: self.id() })
    }

    /// Un évènement court tient sur une ligne, un plus long s'écrit depuis le haut.
    fn chip_class(self, (start, end): (i64, i64)) -> &'static str {
        if end - start < self.board.look.compact_minutes.get() {
            "h-full gap-1 py-0 leading-4"
        } else {
            "h-full flex-col items-start justify-start gap-0 py-1"
        }
    }

    fn event(self, segment: Signal<EventCalendarSegment>) -> impl IntoView {
        let Self { board, view, .. } = self;
        let window = Memo::new(move |before: Option<&(i64, i64)>| {
            segment.with(|one| self.visible(one)).or(before.copied()).unwrap_or_default()
        });
        let place = Memo::new(move |_| segment.with(|one| one.place));
        let style = move || {
            let Place { column, span, columns, .. } = place.get();
            let (start, end) = window.get();
            let part = |count: usize| count as f64 / columns.max(1) as f64;
            let z = segment.with(|one| one.occurrence.event.z_index).unwrap_or(10 + column as i32);
            format!(
                "{};left:calc({TRACK} * {});width:calc({TRACK} * {});--ec-z:{z}",
                block(start, end, self.bounds().0),
                part(column),
                part(span)
            )
        };
        let class = Signal::derive(move || {
            cn!(
                if place.get().columns > 1 { "ring-background ring-1" } else { "" },
                self.chip_class(window.get()),
                board.class(|classes| classes.timed_chip)
            )
        });
        let chip = Chip { board, view, segment, class, is_preview: false, keeps_focus: false };
        view! {
            <div
                // Un quart d'heure reste lisible. Au survol, un évènement serré passe devant ses voisins.
                class="absolute z-(--ec-z) min-h-(--ec-event-min-h,1.5rem) px-0.5 hover:z-40"
                style=style
            >
                {chip.view()}
            </div>
        }
    }

    fn ghost(self, drag: &EventCalendarDrag, window: (i64, i64)) -> impl IntoView + use<> {
        let Self { board, view, day, .. } = self;
        let (is_move, valid) = (drag.is_move(), drag.valid);
        let content = (!is_move).then(|| {
            let segment = EventCalendarSegment {
                occurrence: moved(drag, false),
                day,
                is_start: true,
                is_end: true,
                minutes: Some(window),
                place: Place::default(),
            };
            let class = cn!(
                self.chip_class(window),
                board.class(|classes| classes.timed_chip),
                "inset-ring-0",
                if valid { "" } else { "opacity-60" }
            );
            preview(board, view, segment, class)
        });
        let color = color_var(drag.occurrence.event.color.as_deref());
        let class = cn!(
            "pointer-events-none absolute inset-x-0.5 z-50 min-h-(--ec-event-min-h,1.5rem)",
            ghost_class(is_move, valid),
            board.class(|classes| classes.drag_ghost)
        );
        let style = format!("{};{color}", block(window.0, window.1, self.bounds().0));
        view! {
            <div
                data-slot="event-calendar-drag-ghost"
                data-kind=kind(drag)
                data-drop-invalid=(!valid).then_some("true")
                class=class
                style=style
            >
                {content}
            </div>
        }
    }

    /// Créneau en cours de tracé, avec ses horaires.
    fn draft(self, slot: ScheduleSlot, (start, end): (i64, i64)) -> impl IntoView {
        let board = self.board;
        let range = MomentRange::new(slot.start, slot.end);
        let class = cn!(
            draft::BOX,
            "pointer-events-none absolute inset-x-0.5 z-40 overflow-hidden",
            board.class(|classes| classes.slot_draft)
        );
        view! {
            <div data-slot="event-calendar-slot-draft" class=class style=block(start, end, self.bounds().0)>
                <span class=cn!("block", draft::LABEL)>{board.event_time(range, false)}</span>
            </div>
        }
    }

    // -------------------------------------------------------------- journées entières

    /// Case des journées entières. Celle d'une ressource contient ses évènements ; dans les autres vues, des barres
    /// passent par-dessus les cases.
    pub fn all_day_cell(self) -> AnyView {
        const CHIP: &str = "h-[calc(var(--ec-month-bar-h,1.625rem)-0.125rem)]";
        let Self { board, view, day, resource, .. } = self;
        let rules = board.rules;
        let look = DayLook::new(board, day);
        let drop = drop_on(board, day, true);
        let drafted = draft_on(board, day);
        let class = move || {
            cn!(
                "relative flex min-w-0 flex-col gap-0.5 border-e px-1 py-1.5 last:border-e-0",
                if resource.is_some() { "min-h-[calc(var(--ec-month-bar-h,1.625rem)+0.625rem)]" } else { "" },
                look.off_class.get(),
                board.day_class(day),
                match drafted.get() {
                    Some((_, starts, ends)) => cn!(
                        draft::SURFACE,
                        draft::SEGMENT,
                        // Le tracé ne retient pas la ressource : chaque case du jour se marque à part.
                        if starts || resource.is_some() { draft::START } else { "" },
                        if ends || resource.is_some() { draft::END } else { "" },
                        board.class(|classes| classes.slot_draft)
                    ),
                    None => String::new(),
                },
                board.class(|classes| classes.all_day_cell)
            )
        };
        let label = move || {
            let (slot, ..) = drafted.get().filter(|(_, starts, _)| *starts && resource.is_none())?;
            let range = MomentRange::new(slot.start, slot.end);
            let class = cn!("pointer-events-none absolute inset-x-1 top-1/2 -translate-y-1/2", draft::LABEL);
            Some(view! { <span aria-hidden="true" class=class>{board.day_range(range)}</span> })
        };
        let own = resource.map(|_| {
            let bars = Memo::new(move |_| {
                let mut bars = board.index.get().day(day).all_day;
                bars.retain(|bar| self.owns(bar.occurrence.event.resource_id.as_deref()));
                bars
            });
            let chip = move |segment| {
                let class = Signal::stored(CHIP.to_string());
                Chip { board, view, segment, class, is_preview: false, keeps_focus: false }.view()
            };
            let mark = move || {
                drop.get().map(|drop| {
                    let class = cn!(
                        "pointer-events-none absolute inset-0.5 z-10 rounded-sm border border-dashed",
                        if drop == "valid" { "border-primary/50" } else { "border-destructive/60" },
                        board.class(|classes| classes.drop_indicator)
                    );
                    view! {
                        <span
                            aria-hidden="true"
                            data-slot="event-calendar-drop-indicator"
                            data-drop-target=drop
                            class=class
                        ></span>
                    }
                })
            };
            view! {
                {each_segment(bars, chip)}
                {mark}
            }
        });
        view! {
            <div
                data-slot="event-calendar-all-day-cell"
                data-ec-day=move || rules.zone.get().midnight(day).millis().to_string()
                data-drop-target=move || drop.get()
                data-off=look.is_off
                class=class
                on:pointerdown=move |ev: PointerEvent| {
                    if is_direct(&ev) {
                        board.begin(Gesture::Create(day, true), &ev);
                    }
                }
                on:click=move |ev: MouseEvent| {
                    if is_direct(&ev) {
                        click_slot(board, whole_day(board, day, self.id()), ev);
                    }
                }
            >
                {label}
                {own}
            </div>
        }
        .into_any()
    }
}
