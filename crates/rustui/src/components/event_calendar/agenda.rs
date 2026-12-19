//! Agenda : les évènements de la période, jour par jour.

use super::chip::{Chip, truthy};
use super::model::{CalendarView, EventCalendarSegment};
use super::store::Board;
use crate::cn;
use crate::components::{IconStack, ScrollArea};
use crate::date::Date;
use crate::icons::{Icon, lucide};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

/// Vue de l'agenda. Le nombre de jours vient de la prop `agenda_days` du calendrier.
#[component]
pub fn EventCalendarAgendaView(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let board = expect_context::<Board>();
    // Seuls les jours qui ont au moins un évènement apparaissent.
    let days = Memo::new(move |_| {
        let (shown, _) = board.days.get();
        let index = board.index.get();
        shown.iter().filter(|day| index.day(*day).all().next().is_some()).collect::<Vec<Date>>()
    });
    let is_empty = Memo::new(move |_| days.with(Vec::is_empty));
    let body = move || {
        if is_empty.get() {
            return no_events(board).into_any();
        }
        view! {
            // Le bas du calendrier ferme déjà la dernière ligne.
            <div class="flex flex-col [&>*:last-child>*:last-child]:border-b-0">
                <For each=move || days.get() key=|day| *day children=move |day| agenda_day(board, day) />
            </div>
        }
        .into_any()
    };
    let name = move || {
        let range = board.days.get().0.moments(board.rules.zone.get());
        board.day_range(range)
    };
    view! {
        <div
            data-slot="event-calendar-agenda-view"
            data-view="agenda"
            role="group"
            aria-label=name
            class=move || {
                cn!(
                    "flex min-h-0 flex-1 flex-col overflow-hidden border-t",
                    board.class(|classes| classes.agenda_view),
                    class.get().unwrap_or_default()
                )
            }
        >
            {move || {
                if board.look.native_scroll.get() {
                    view! {
                        <div
                            data-slot="scroll-area-viewport"
                            data-ec-native-scroll=""
                            class="h-full overflow-y-auto"
                        >
                            {body}
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <ScrollArea class="h-full">{body}</ScrollArea> }.into_any()
                }
            }}
        </div>
    }
}

fn no_events(board: Board) -> impl IntoView {
    let class = move || {
        cn!("flex min-h-72 flex-col items-center justify-center gap-4 py-16", board.class(|classes| classes.no_events))
    };
    let content = move || match board.render.no_events.get_value() {
        Some(render) => render.run(),
        None => view! {
            <IconStack>
                <Icon icon=lucide::CALENDAR_ICON class="size-5" />
            </IconStack>
            <span class="text-muted-foreground text-sm">{move || board.rules.labels.get().no_events}</span>
        }
        .into_any(),
    };
    view! { <div data-slot="event-calendar-no-events" class=class>{content()}</div> }
}

fn agenda_day(board: Board, day: Date) -> impl IntoView {
    let rules = board.rules;
    let segments = Memo::new(move |_| board.index.get().day(day).all().cloned().collect::<Vec<_>>());
    let is_today = Memo::new(move |_| board.today.get() == day);
    let weekday = Signal::derive(move || day.format_in("EEEE", rules.locale.get()));
    let date = Signal::derive(move || day.format_in("MMMM d, yyyy", rules.locale.get()));
    let name = move || {
        let count = segments.with(Vec::len);
        format!("{}, {}, {}", weekday.get(), date.get(), (rules.labels.get().events)(count))
    };
    let header = move || {
        cn!(
            "bg-muted/60 sticky top-0 z-10 flex items-baseline justify-between gap-4 border-b px-4 py-2",
            // L'en-tête, opaque, s'arrête avant la barre de défilement pour ne pas la cacher.
            if board.look.native_scroll.get() { "" } else { "me-2.5" },
            board.class(|classes| classes.agenda_day_header)
        )
    };
    let item_class = Signal::derive(move || {
        cn!(
            "hover:bg-accent/40 gap-3 rounded-none border-b px-4 py-2.5 transition-colors",
            board.class(|classes| classes.agenda_item)
        )
    });
    let item = move |segment: Signal<EventCalendarSegment>| {
        let view = CalendarView::Agenda;
        Chip { board, view, segment, class: item_class, is_preview: false, keeps_focus: false }.view()
    };
    view! {
        <div
            data-slot="event-calendar-agenda-day"
            data-today=truthy(move || is_today.get())
            role="group"
            aria-label=name
        >
            <div data-slot="event-calendar-agenda-day-header" role="heading" {..custom_attribute("aria-level", "3")} class=header>
                <span class=move || {
                    cn!("text-foreground font-semibold", if is_today.get() { "text-primary" } else { "" })
                }>{weekday}</span>
                <span class="text-muted-foreground font-medium tabular-nums">{date}</span>
            </div>
            {each_segment(segments, item)}
        </div>
    }
}

/// Affiche des segments, chacun gardant son élément tant que son occurrence est là.
pub(super) fn each_segment<V: IntoView + 'static>(
    segments: Memo<Vec<EventCalendarSegment>>,
    children: impl Fn(Signal<EventCalendarSegment>) -> V + Clone + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <For
            each=move || segments.get()
            key=|segment| segment.occurrence.key.clone()
            children=move |first| children(follow(segments, first))
        />
    }
}

/// Segment tenu à jour. Celui qui quitte la liste garde sa dernière valeur jusqu'au retrait de son élément.
pub(super) fn follow(
    segments: Memo<Vec<EventCalendarSegment>>,
    first: EventCalendarSegment,
) -> Signal<EventCalendarSegment> {
    let key = first.occurrence.key.clone();
    let own = Memo::new(move |before: Option<&EventCalendarSegment>| {
        let now = segments.with(|segments| segments.iter().find(|one| one.occurrence.key == key).cloned());
        now.unwrap_or_else(|| before.cloned().unwrap_or_else(|| first.clone()))
    });
    own.into()
}
