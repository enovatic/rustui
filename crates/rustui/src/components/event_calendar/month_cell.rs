//! Case d'un jour dans la vue du mois, et liste des évènements qui n'y tiennent pas.

use super::agenda::{each_segment, follow};
use super::chip::{Chip, color_var, draft, truthy};
use super::gesture::Gesture;
use super::ghost::{DayLook, draft_on, drop_on};
use super::model::{CalendarView, EventCalendarDay, EventCalendarSegment, spans_days};
use super::store::{Board, EventCalendarMonthCell, EventCalendarMore};
use crate::behavior::auto_id;
use crate::components::{Popover, PopoverContent, PopoverTrigger, ScrollArea};
use crate::date::Date;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Slot, active_element, body, focus, microtask, query_all, target_of};
use crate::overlay::parts::{fixed, own_class};
use crate::schedule::{MomentRange, ScheduleSlot};
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{MouseEvent, PointerEvent};

const CHIP_HEIGHT: &str = "height:calc(var(--ec-month-bar-h, 1.75rem) - 0.125rem)";

/// Case d'un jour.
#[derive(Clone, Copy)]
pub(super) struct Cell {
    pub board: Board,
    pub day: Date,
    pub cap: Memo<usize>,
    /// Lignes occupées par les barres qui traversent la case.
    pub reserved: Memo<usize>,
    /// Clés des barres qui n'ont pas la place de s'afficher.
    pub hidden: Memo<Vec<String>>,
    pub is_last: bool,
    /// Le nombre d'évènements vient de la hauteur : la ligne « +N » en prend alors une.
    pub auto_fit: Memo<bool>,
    /// Zone mesurée, dans la première case seulement.
    pub probe: Option<Slot>,
}

/// Évènement à heure fixe qu'on déplace au-dessus de la case.
#[derive(Clone, Debug, PartialEq)]
struct Landing {
    minute: i64,
    valid: bool,
    color: Option<String>,
}

/// Ce que la case montre.
#[derive(Clone, Debug, Default, PartialEq)]
struct Split {
    shown: Vec<EventCalendarSegment>,
    overflow: usize,
    /// Rang où l'évènement déplacé prendrait place.
    landing: Option<usize>,
    /// Il irait rejoindre la liste « +N ».
    lands_in_more: bool,
}

#[derive(Clone, Copy)]
struct Content {
    day: Memo<EventCalendarDay>,
    landing: Memo<Option<Landing>>,
    split: Memo<Split>,
    /// Évènements de la liste « +N » : jamais ceux que la case montre déjà.
    overflow: Memo<Vec<EventCalendarSegment>>,
}

impl Cell {
    fn content(self) -> Content {
        let Self { board, day, cap, reserved, hidden, auto_fit, .. } = self;
        let own = Memo::new(move |_| board.index.get().day(day));
        let landing = Memo::new(move |_| {
            let zone = board.rules.zone.get();
            board.drag.with(|drag| {
                let drag = drag.as_ref().filter(|drag| drag.is_move() && !drag.all_day)?;
                if spans_days(drag.range(), zone) || zone.date(drag.start) != day {
                    return None;
                }
                // De retour sur son jour, l'évènement estompé marque déjà la place.
                (zone.date(drag.occurrence.start) != day).then(|| Landing {
                    minute: drag.start.minutes_since(zone.midnight(day)),
                    valid: drag.valid,
                    color: drag.occurrence.event.color.clone(),
                })
            })
        });
        let rows = Memo::new(move |_| cap.get().saturating_sub(reserved.get()));
        let kept = move |is_over: bool| {
            let rows = rows.get();
            if is_over && auto_fit.get() { rows.saturating_sub(1) } else { rows }
        };
        let at_rest = Memo::new(move |_| {
            let count = own.with(|own| own.timed.len());
            kept(hidden.with(|hidden| !hidden.is_empty()) || count > rows.get())
        });
        let overflow = Memo::new(move |_| {
            own.with(|own| {
                let is_hidden = |bar: &&EventCalendarSegment| hidden.with(|keys| keys.contains(&bar.occurrence.key));
                let bars = own.all_day.iter().filter(is_hidden);
                bars.chain(own.timed.iter().skip(at_rest.get())).cloned().collect::<Vec<_>>()
            })
        });
        let split = Memo::new(move |_| {
            let first = |count: usize| own.with(|own| own.timed.iter().take(count).cloned().collect::<Vec<_>>());
            let Some(landing) = landing.get() else {
                let overflow = overflow.with(Vec::len);
                return Split { shown: first(at_rest.get()), overflow, ..Split::default() };
            };
            // La case telle qu'elle sera une fois l'évènement relâché.
            let (count, rank) = own.with(|own| {
                let before = own.timed.iter().filter(|one| one.start_minute() <= landing.minute).count();
                (own.timed.len(), before)
            });
            let beyond = hidden.with(Vec::len);
            let is_over = beyond > 0 || count + 1 > rows.get();
            let places = if is_over { kept(true) } else { count + 1 };
            let lands_in_more = rank >= places;
            let shown = first(if lands_in_more { places } else { places.saturating_sub(1) });
            Split {
                overflow: beyond + (count - shown.len()) + usize::from(lands_in_more),
                shown,
                landing: (!lands_in_more).then_some(rank),
                lands_in_more,
            }
        });
        Content { day: own, landing, split, overflow }
    }

    pub fn view(self) -> AnyView {
        let Self { board, day, .. } = self;
        let rules = board.rules;
        let content = self.content();
        let look = DayLook::new(board, day);
        let is_outside = Memo::new(move |_| !board.days.get().1.contains(day));
        let drop = drop_on(board, day, false);
        let drafted = draft_on(board, day);
        let root = Slot::new();
        restore_focus(board, root, content.split);

        let inside = match board.render.month_cell {
            None => self.inside(content, look.is_today, is_outside).into_any(),
            Some(render) => render.run(EventCalendarMonthCell {
                day,
                segments: content.day.into(),
                is_today: look.is_today.into(),
                is_outside: is_outside.into(),
                overflow: Signal::derive(move || content.split.with(|split| split.overflow)),
                default_content: (move || self.inside(content, look.is_today, is_outside)).into(),
            }),
        };
        let class = move || {
            cn!(
                "group/ec-cell relative flex min-h-0 min-w-0 flex-col overflow-hidden",
                if self.is_last { "" } else { "border-e" },
                if is_outside.get() && !rules.outside_days.get() { "invisible" } else { "" },
                look.off_class.get(),
                if look.is_today.get() { "bg-primary/3 border-b-primary/40 relative border-b-2" } else { "" },
                if look.is_today.get() { board.look.today_class.get().unwrap_or_default() } else { String::new() },
                board.day_class(day),
                if drafted.with(Option::is_some) { draft::SURFACE } else { "" },
                board.class(|classes| classes.month_cell)
            )
        };
        let slot = move || whole_day(board, day, None);
        let pressed = move |ev: PointerEvent| {
            let own = "[data-slot=event-calendar-event],[data-slot=event-calendar-more]";
            if target_of(&ev).is_some_and(|el| el.closest(own).ok().flatten().is_none()) {
                board.begin(Gesture::Create(day, true), &ev);
            }
        };
        view! {
            <div
                role="gridcell"
                data-slot="event-calendar-month-cell"
                data-today=truthy(move || look.is_today.get())
                data-outside=truthy(move || is_outside.get())
                data-weekend=truthy(move || board.is_weekend(day))
                data-ec-day=move || rules.zone.get().midnight(day).millis().to_string()
                data-drop-target=move || drop.get()
                data-off=look.is_off
                data-draft=move || drafted.with(Option::is_some).then_some("")
                aria-label=move || day.format_in(rules.labels.get().day_name, rules.locale.get())
                class=class
                on:pointerdown=pressed
                on:click=move |ev: MouseEvent| click_slot(board, slot(), ev)
                {..root.capture()}
            >
                {move || drafted.get().map(|(slot, starts, ends)| draft_cell(board, slot, starts, ends))}
                {inside}
            </div>
        }
        .into_any()
    }

    fn inside(self, content: Content, is_today: Memo<bool>, is_outside: Memo<bool>) -> impl IntoView {
        let Self { board, day, reserved, probe, .. } = self;
        let Content { landing, split, overflow, .. } = content;
        let rules = board.rules;
        let shown = Memo::new(move |_| split.with(|split| split.shown.clone()));
        let spacer = move || {
            let lanes = reserved.get();
            (lanes > 0).then(|| {
                let style = format!("height:calc({lanes} * var(--ec-month-bar-h, 1.75rem) - 0.125rem)");
                view! { <div aria-hidden="true" class="shrink-0" style=style></div> }
            })
        };
        // Les évènements, et la place de celui qu'on déplace parmi eux.
        // `split` d'abord et seul : un effet qui lirait `shown`, qui en dérive, avant lui manquerait ses changements.
        let items = move || {
            let Split { shown, landing, .. } = split.get();
            let mut items: Vec<Option<EventCalendarSegment>> = shown.into_iter().map(Some).collect();
            if let Some(rank) = landing {
                items.insert(rank.min(items.len()), None);
            }
            items
        };
        let item = move |item: Option<EventCalendarSegment>| match item {
            None => placeholder(board, landing).into_any(),
            Some(first) => {
                let class = Signal::stored("shrink-0".to_string());
                let (view, segment) = (CalendarView::Month, follow(shown, first));
                Chip { board, view, segment, class, is_preview: false, keeps_focus: true }.view()
            }
        };
        let has_more = Memo::new(move |_| split.with(|split| split.overflow > 0));
        let more = move || {
            has_more.get().then(|| {
                let into = Memo::new(move |_| landing.get().filter(|_| split.with(|split| split.lands_in_more)));
                let count = Memo::new(move |_| split.with(|split| split.overflow));
                more(board, day, count, overflow, into)
            })
        };
        let number = move || {
            cn!(
                "flex size-5 items-center justify-center rounded-full",
                if is_outside.get() { "text-muted-foreground" } else { "" },
                if is_today.get() { "bg-primary text-primary-foreground font-light" } else { "" },
                board.class(|classes| classes.month_day_number)
            )
        };
        let body = move || {
            cn!(
                // Le retrait horizontal est celui des barres : tous les évènements d'une case ont les mêmes bords.
                "flex min-h-0 flex-1 flex-col gap-0.5 overflow-hidden px-1 pt-1.5",
                board.class(|classes| classes.month_cell_content)
            )
        };
        let footer = move || {
            cn!("flex items-center justify-end gap-1 px-2 pb-1.5", board.class(|classes| classes.month_cell_footer))
        };
        view! {
            <div {..probe.unwrap_or_else(Slot::new).capture()} class=body>
                {spacer}
                <For
                    each=items
                    key=|item| item.as_ref().map(|segment| segment.occurrence.key.clone())
                    children=item
                />
                {more}
            </div>
            <div class=footer>
                {add_button(board, day)}
                <span data-slot="event-calendar-month-day-number" class=number>
                    {move || day.format_in(rules.labels.get().month_cell_day, rules.locale.get())}
                </span>
            </div>
        }
    }
}

/// Créneau d'une journée entière.
pub(super) fn whole_day(board: Board, day: Date, resource_id: Option<String>) -> ScheduleSlot {
    let zone = board.rules.zone.get_untracked();
    ScheduleSlot { start: zone.midnight(day), end: zone.midnight(day.add_days(1)), all_day: true, resource_id }
}

/// Transmet le clic sur un créneau libre, sauf s'il termine un geste.
pub(super) fn click_slot(board: Board, slot: ScheduleSlot, ev: MouseEvent) {
    if !board.gestures.just_ended()
        && !board.gestures.just_pressed()
        && let Some(click) = board.on.slot_click
    {
        click.run((slot, ev));
    }
}

/// Place que prendrait l'évènement déplacé.
fn placeholder(board: Board, landing: Memo<Option<Landing>>) -> impl IntoView {
    let is_valid = move || landing.with(|landing| landing.as_ref().is_none_or(|landing| landing.valid));
    let class = move || {
        cn!(
            "shrink-0 rounded-sm border border-dashed",
            if is_valid() {
                "border-(--ec-event-color)/50 bg-(--ec-event-color)/8"
            } else {
                "border-destructive/70 bg-destructive/10"
            },
            board.class(|classes| classes.drag_ghost)
        )
    };
    view! {
        <div
            aria-hidden="true"
            data-slot="event-calendar-drop-placeholder"
            data-drop-invalid=truthy(move || !is_valid())
            class=class
            style=move || landing_style(landing)
        ></div>
    }
}

fn landing_style(landing: Memo<Option<Landing>>) -> String {
    let color = landing.with(|landing| color_var(landing.as_ref().and_then(|landing| landing.color.as_deref())));
    format!("{color};{CHIP_HEIGHT}")
}

/// Partie d'un créneau en cours de tracé. La première porte les dates.
fn draft_cell(board: Board, slot: ScheduleSlot, starts: bool, ends: bool) -> impl IntoView {
    let label = starts.then(|| {
        let range = MomentRange::new(slot.start, slot.end);
        view! {
            <span class=cn!("absolute inset-x-1 bottom-1", draft::LABEL)>{move || board.day_range(range)}</span>
        }
    });
    let class = cn!(
        "pointer-events-none absolute inset-0 z-10",
        draft::SEGMENT,
        if starts { draft::START } else { "" },
        if ends { draft::END } else { "" },
        board.class(|classes| classes.slot_draft)
    );
    view! { <span aria-hidden="true" data-slot="event-calendar-slot-draft" class=class>{label}</span> }
}

/// Bouton d'ajout, visible au survol de la case et caché pendant un geste.
fn add_button(board: Board, day: Date) -> impl IntoView {
    let is_shown = Memo::new(move |_| {
        board.look.day_add_button.get() && board.drag.with(Option::is_none) && board.draft.with(Option::is_none)
    });
    let class = move || {
        cn!(
            "bg-primary text-primary-foreground flex size-5 cursor-pointer items-center justify-center rounded-sm opacity-0 transition-opacity group-hover/ec-cell:opacity-100 focus-visible:opacity-100",
            board.class(|classes| classes.day_add_button)
        )
    };
    let add = move |ev: MouseEvent| {
        ev.stop_propagation();
        if let Some(click) = board.on.slot_click {
            click.run((whole_day(board, day, None), ev));
        }
    };
    move || {
        is_shown.get().then(|| {
            view! {
                <button
                    type="button"
                    data-slot="event-calendar-day-add"
                    aria-label=move || board.rules.labels.get().add_event
                    class=class
                    on:click=add
                >
                    <Icon icon=lucide::PLUS_ICON class="size-3.5" />
                </button>
            }
        })
    }
}

/// Un évènement déplacé change de clé, donc d'élément : le focus qu'il avait passe à celui qui le remplace.
fn restore_focus(board: Board, root: Slot, split: Memo<Split>) {
    Effect::new(move |_| {
        split.track();
        if board.focused.with_value(|focused| focused.as_ref().is_none_or(|one| one.el.is_connected())) {
            return;
        }
        microtask(move || {
            let Some(root) = root.peek() else { return };
            let found = board.focused.try_with_value(|focused| {
                let focused = focused.as_ref().filter(|one| !one.el.is_connected())?;
                let same = |one: &EventCalendarSegment| {
                    one.occurrence.event.id == focused.event && one.occurrence.index == focused.index
                };
                split.with_untracked(|split| split.shown.iter().position(same))
            });
            let Some(at) = found.flatten() else { return };
            if active_element().is_some_and(|active| active != body()) {
                return;
            }
            if let Some(el) = query_all(&root, "[data-slot=event-calendar-event]").get(at) {
                board.focused.set_value(None);
                focus(el, false);
            }
        });
    });
}

// ------------------------------------------------------------------ « +N »

/// Bouton « +N », qui ouvre la liste des évènements cachés.
fn more(
    board: Board,
    day: Date,
    count: Memo<usize>,
    segments: Memo<Vec<EventCalendarSegment>>,
    into: Memo<Option<Landing>>,
) -> impl IntoView {
    let rules = board.rules;
    let open = RwSignal::new(false);
    // La liste cacherait la place visée.
    Effect::new(move |_| {
        if board.drag.with(Option::is_some) {
            open.set(false);
        }
    });
    let state = move || EventCalendarMore { day, count: count.get(), segments: segments.get() };
    let class = move || {
        cn!(
            "text-muted-foreground hover:text-foreground cursor-pointer truncate rounded-sm px-1.5 text-start",
            match into.get() {
                None => "",
                Some(Landing { valid: true, .. }) => {
                    "flex shrink-0 items-center border border-dashed text-foreground border-(--ec-event-color)/50 bg-(--ec-event-color)/8"
                }
                Some(_) => {
                    "flex shrink-0 items-center border border-dashed border-destructive/70 bg-destructive/10 text-destructive"
                }
            },
            board.class(|classes| classes.more_indicator)
        )
    };
    let render = As::button()
        .slot("event-calendar-more")
        .class(Signal::derive(class))
        .attrs([
            ("type", fixed("button")),
            ("data-drop-into", Signal::derive(move || into.with(Option::is_some).then(String::new))),
            ("data-drop-invalid", Signal::derive(move || into.get().filter(|into| !into.valid).map(|_| String::new()))),
            ("style", Signal::derive(move || into.with(Option::is_some).then(|| landing_style(into)))),
        ])
        .on(ev::click, |ev: MouseEvent| ev.stop_propagation());
    let toggled = move |next: bool| {
        let is_refused = next && board.on.more_click.is_some_and(|click| !click.run(untrack(state)));
        open.set(next && !is_refused);
    };
    let title = Signal::derive(move || day.format_in(rules.labels.get().more_day_header, rules.locale.get()));
    let heading = auto_id(MaybeProp::default());
    let has_own = board.render.more_content.is_some();
    let named_by = move || heading.get().filter(|_| !has_own);
    let name = move || has_own.then(|| title.get());
    let content = move || match board.render.more_content {
        Some(render) => (move || render.run((state(), Callback::new(move |()| open.set(false))))).into_any(),
        None => list(board, title, heading, segments).into_any(),
    };
    let popover = Signal::derive(move || cn!("w-64 gap-1! p-2! text-xs", board.class(|classes| classes.more_popover)));
    let text = move || match board.render.more {
        Some(render) => render.run(state()),
        None => (rules.labels.get().more)(count.get()).into_any(),
    };
    view! {
        <Popover open=open on_open_change=toggled>
            <PopoverTrigger render=render>{text}</PopoverTrigger>
            <PopoverContent
                class=popover
                align=board.look.more_align
                attr:data-slot="event-calendar-more-popover"
                attr:aria-labelledby=named_by
                attr:aria-label=name
            >
                {content()}
            </PopoverContent>
        </Popover>
    }
}

fn list(
    board: Board,
    title: Signal<String>,
    heading: Signal<Option<String>>,
    segments: Memo<Vec<EventCalendarSegment>>,
) -> impl IntoView {
    let chip = move |segment: Signal<EventCalendarSegment>| {
        let class = own_class("py-0.5".into());
        Chip { board, view: CalendarView::Month, segment, class, is_preview: false, keeps_focus: false }.view()
    };
    // La liste dépasse dans le retrait de la fenêtre : la barre de défilement s'y loge, sans rogner l'anneau de focus.
    let chips = move || {
        view! { <div class="flex flex-col gap-1 py-1 ps-1 pe-4">{each_segment(segments, chip)}</div> }
    };
    let class = move || {
        cn!("text-muted-foreground px-1 py-1 text-xs font-medium", board.class(|classes| classes.more_popover_header))
    };
    let scrolled = if board.look.native_scroll.get_untracked() {
        view! {
            <div
                data-ec-native-scroll=""
                class="-me-2 max-h-(--ec-more-max-height,16rem) min-h-0 overflow-y-auto"
            >
                {chips()}
            </div>
        }
        .into_any()
    } else {
        view! {
            <ScrollArea class="-me-2 min-h-0 **:data-[slot=scroll-area-viewport]:max-h-(--ec-more-max-height,16rem)">
                {chips()}
            </ScrollArea>
        }
        .into_any()
    };
    view! {
        <div id=move || heading.get() class=class>{title}</div>
        {scrolled}
    }
}
