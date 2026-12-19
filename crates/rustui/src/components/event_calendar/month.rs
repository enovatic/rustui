//! Vue du mois : une grille de semaines, les évènements de plusieurs jours en barres continues par-dessus.

use super::agenda::each_segment;
use super::chip::{Chip, moved};
use super::ghost::{Columns, DayGhost};
use super::model::{CalendarView, DaySpan, EventCalendarSegment, is_bar};
use super::month_cell::Cell;
use super::store::{Board, EventCalendarDayHeader, EventCalendarDrag};
use crate::cn;
use crate::date::Date;
use crate::overlay::dom::{Slot, css, observe_size, px, style_of};
use leptos::prelude::*;

/// Évènements par case quand la hauteur ne se mesure pas.
const FALLBACK: usize = 3;

/// Vue du mois.
#[component]
pub fn EventCalendarMonthView(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Nombre maximal d'évènements par case. Par défaut, la prop `max_events_per_cell` du calendrier.
    #[prop(into, optional)]
    max_events_per_cell: MaybeProp<usize>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let look = board.look;
    let weeks = Memo::new(move |_| {
        let (shown, weekends) = (board.days.get().0, board.shows_weekends());
        let days: Vec<Date> = shown.iter().collect();
        let row = |row: &[Date]| row.iter().copied().filter(|day| weekends || !board.is_weekend(*day)).collect();
        days.chunks(7).map(row).collect::<Vec<Vec<Date>>>()
    });
    let wanted = Memo::new(move |_| max_events_per_cell.get().or_else(|| look.max_events.get()));
    // Seule une case à la hauteur bornée se mesure : quand la page défile, la case grandit avec son contenu.
    let auto_fit = Memo::new(move |_| wanted.get().is_none() && !look.page_scroll.get());
    let (bar, content) = (Slot::new(), Slot::new());
    let fitting = RwSignal::new(None::<usize>);
    let measure = move || {
        let (Some(bar), Some(content)) = (bar.peek(), content.peek()) else { return };
        let bar = bar.get_bounding_client_rect().height();
        if bar <= 0.0 {
            return;
        }
        let style = style_of(&content);
        let gap = px(&css(&style, "row-gap"));
        let room = f64::from(content.client_height()) - px(&css(&style, "padding-top"));
        // La dernière ligne n'est pas suivie d'un intervalle.
        let count = ((room + gap) / bar).floor().max(1.0) as usize;
        fitting.maybe_update(|now| now.replace(count) != Some(count));
    };
    Effect::new(move |_| {
        let (_, content) = (bar.get(), content.get());
        if let Some(content) = content.filter(|_| auto_fit.get()) {
            measure();
            observe_size(&content, measure);
        }
    });
    let cap = Memo::new(move |_| match (wanted.get(), auto_fit.get()) {
        (Some(count), _) => count,
        (None, true) => fitting.get().unwrap_or(FALLBACK),
        (None, false) => FALLBACK,
    });
    let columns = Memo::new(move |_| {
        let numbers = if board.shows_week_numbers() { "var(--ec-week-number-w, 2.75rem) " } else { "" };
        let count = weeks.with(|weeks| weeks.first().map_or(0, Vec::len));
        format!("{numbers}repeat({count}, minmax(0, 1fr))")
    });
    let rows = move || {
        let count = weeks.with(Vec::len);
        if look.page_scroll.get() {
            format!("grid-template-rows:repeat({count}, minmax(var(--ec-month-row-min-h, 8rem), auto))")
        } else {
            format!("grid-template-rows:repeat({count}, minmax(0, 1fr))")
        }
    };
    let row = move |(at, week): (usize, Vec<Date>)| {
        Row { board, week: StoredValue::new(week), columns, cap, auto_fit, probe: (at == 0).then_some(content) }.view()
    };
    view! {
        <div
            data-slot="event-calendar-month-view"
            data-view="month"
            role="grid"
            aria-label=move || board.title()
            class=move || {
                cn!(
                    "flex flex-col border-t",
                    if look.page_scroll.get() { "" } else { "min-h-0 flex-1 overflow-hidden" },
                    board.class(|classes| classes.month_view),
                    class.get().unwrap_or_default()
                )
            }
        >
            {header(board, weeks, columns)}
            <div
                data-slot="event-calendar-month-body"
                class=move || {
                    cn!(
                        "grid",
                        if look.page_scroll.get() { "" } else { "min-h-0 flex-1" },
                        board.class(|classes| classes.month_body)
                    )
                }
                style=rows
            >
                {move || weeks.get().into_iter().enumerate().map(row).collect_view()}
            </div>
            {move || {
                auto_fit
                    .get()
                    .then(|| {
                        view! {
                            <div
                                aria-hidden="true"
                                class="pointer-events-none invisible absolute h-[var(--ec-month-bar-h,1.75rem)] w-0"
                                {..bar.capture()}
                            ></div>
                        }
                    })
            }}
        </div>
    }
}

/// Noms des jours. Ils raccourcissent quand le calendrier est étroit.
fn header(board: Board, weeks: Memo<Vec<Vec<Date>>>, columns: Memo<String>) -> impl IntoView {
    let rules = board.rules;
    let day = move |day: Date| {
        let name = move |narrow: bool| {
            let labels = rules.labels.get();
            let pattern = if narrow { labels.month_day_header_narrow } else { labels.month_day_header };
            day.format_in(pattern, rules.locale.get())
        };
        let content = match board.render.day_header {
            Some(render) => {
                let is_today = Signal::derive(move || board.today.get() == day);
                render.run(EventCalendarDayHeader { day, view: CalendarView::Month, is_today })
            }
            None => view! {
                <span class="@max-[36rem]:hidden">{move || name(false)}</span>
                <span class="hidden @max-[36rem]:inline">{move || name(true)}</span>
            }
            .into_any(),
        };
        let class = move || {
            cn!(
                "text-muted-foreground truncate px-2 py-1.5 font-medium",
                board.class(|classes| classes.month_day_header)
            )
        };
        view! { <div role="columnheader" class=class>{content}</div> }
    };
    let corner = move || {
        board.shows_week_numbers().then(|| {
            let class = move || cn!("border-e px-2 py-1.5", board.class(|classes| classes.week_number));
            view! { <div role="columnheader" aria-hidden="true" class=class></div> }
        })
    };
    view! {
        <div
            role="row"
            data-slot="event-calendar-month-header"
            class=move || cn!("@container grid border-b", board.class(|classes| classes.month_header))
            style=move || format!("grid-template-columns:{}", columns.get())
        >
            {corner}
            {move || weeks.with(|weeks| weeks.first().cloned()).unwrap_or_default().into_iter().map(day).collect_view()}
        </div>
    }
}

/// Une semaine.
#[derive(Clone, Copy)]
struct Row {
    board: Board,
    /// Jours affichés.
    week: StoredValue<Vec<Date>>,
    columns: Memo<String>,
    cap: Memo<usize>,
    auto_fit: Memo<bool>,
    probe: Option<Slot>,
}

/// Dernier jour d'une barre, compris.
fn last_day(bar: &EventCalendarSegment) -> Date {
    bar.day.add_days(bar.place.span as i64 - 1)
}

impl Row {
    /// Semaine entière, même quand les week-ends sont masqués.
    fn span(self) -> DaySpan {
        let first = self.week.with_value(|week| week[0]).start_of_week(self.board.rules.week_start.get());
        DaySpan { start: first, end: first.add_days(7) }
    }

    fn columns_of(self, bar: &EventCalendarSegment) -> Option<Columns> {
        self.week.with_value(|week| Columns::of(week, |day| day >= bar.day && day <= last_day(bar)))
    }

    fn view(self) -> AnyView {
        let Self { board, week, columns, cap, auto_fit, probe } = self;
        let bars = Memo::new(move |_| board.index.get().week(self.span().start));
        let shown = Memo::new(move |_| {
            let fits = |bar: &&EventCalendarSegment| bar.place.lane < cap.get() && self.columns_of(bar).is_some();
            bars.with(|bars| bars.iter().filter(fits).cloned().collect::<Vec<_>>())
        });
        let last = week.with_value(Vec::len) - 1;
        let cell = move |(at, day): (usize, Date)| {
            let covers = move |bar: &&EventCalendarSegment| day >= bar.day && day <= last_day(bar);
            let reserved = Memo::new(move |_| {
                let lanes = |shown: &Vec<EventCalendarSegment>| {
                    shown.iter().filter(covers).map(|bar| bar.place.lane + 1).max().unwrap_or_default()
                };
                shown.with(lanes)
            });
            let hidden = Memo::new(move |_| {
                let cap = cap.get();
                let keys = |bars: &Vec<EventCalendarSegment>| {
                    let beyond = bars.iter().filter(covers).filter(|bar| bar.place.lane >= cap);
                    beyond.map(|bar| bar.occurrence.key.clone()).collect::<Vec<_>>()
                };
                bars.with(keys)
            });
            let probe = probe.filter(|_| at == 0);
            Cell { board, day, cap, reserved, hidden, is_last: at == last, auto_fit, probe }.view()
        };
        let number = move || {
            board.shows_week_numbers().then(|| {
                let rules = board.rules;
                let number = move || {
                    let week = week.with_value(|week| week[0]);
                    week.week(rules.week_start.get(), rules.locale.get().first_week_contains)
                };
                let class = move || {
                    cn!(
                        "text-muted-foreground border-e px-2 pt-1 tabular-nums",
                        board.class(|classes| classes.week_number)
                    )
                };
                view! {
                    <div role="rowheader" data-slot="event-calendar-week-number" class=class>
                        {move || (rules.labels.get().week)(number())}
                    </div>
                }
            })
        };
        view! {
            <div
                role="row"
                data-slot="event-calendar-month-row"
                class=move || {
                    cn!(
                        "relative grid min-h-0 border-b last:border-b-0",
                        board.class(|classes| classes.month_row)
                    )
                }
                style=move || format!("grid-template-columns:{}", columns.get())
            >
                {number}
                {week.get_value().into_iter().enumerate().map(cell).collect_view()}
                {self.overlay(shown)}
            </div>
        }
        .into_any()
    }

    /// Barres posées par-dessus les cases. Les clics passent au travers, sauf sur elles.
    fn overlay(self, shown: Memo<Vec<EventCalendarSegment>>) -> impl IntoView {
        const BAR: &str = "h-[calc(var(--ec-month-bar-h,1.75rem)-0.125rem)]";
        let Self { board, week, columns, .. } = self;
        let offset = move || usize::from(board.shows_week_numbers());
        let ghost = Memo::new(move |_| {
            let zone = board.rules.zone.get();
            board.drag.with(|drag| {
                // Un évènement d'un seul jour qu'on déplace se montre dans la case même.
                let shown = |drag: &&EventCalendarDrag| !drag.is_move() || is_bar(&moved(drag, drag.all_day), zone);
                let drag = drag.as_ref().filter(shown)?;
                week.with_value(|week| DayGhost::new(drag, week, self.span(), zone))
            })
        });
        let lane = move |ghost: &DayGhost| {
            let own = |bar: &&EventCalendarSegment| bar.occurrence.key == ghost.drag.occurrence.key;
            board.index.get().week(self.span().start).iter().find(own).map_or(0, |bar| bar.place.lane)
        };
        let is_empty = Memo::new(move |_| shown.with(Vec::is_empty) && ghost.with(Option::is_none));
        let bar = move |segment: Signal<EventCalendarSegment>| {
            let style = move || {
                let place = |bar: &EventCalendarSegment| Some(self.columns_of(bar)?.style(offset(), bar.place.lane));
                segment.with(place)
            };
            let class = move || cn!("pointer-events-auto min-w-0 px-1", board.class(|classes| classes.month_bar));
            let chip = Chip {
                board,
                view: CalendarView::Month,
                segment,
                class: Signal::stored(BAR.to_string()),
                is_preview: false,
                keeps_focus: false,
            };
            view! { <div class=class style=style>{chip.view()}</div> }
        };
        let ghost = move || {
            ghost.get().map(|ghost| {
                let style = ghost.columns.style(offset(), lane(&ghost));
                view! {
                    <div
                        aria-hidden="true"
                        class=cn!("min-w-0 px-1", board.class(|classes| classes.month_bar))
                        style=style
                    >
                        {ghost.view(board, CalendarView::Month, BAR)}
                    </div>
                }
            })
        };
        move || {
            (!is_empty.get()).then(|| {
                let class = move || {
                    cn!(
                        "pointer-events-none absolute inset-x-0 top-0 z-10 grid pt-1.5",
                        board.class(|classes| classes.month_bar_overlay)
                    )
                };
                let style = move || {
                    format!("grid-template-columns:{};grid-auto-rows:var(--ec-month-bar-h, 1.75rem)", columns.get())
                };
                view! {
                    <div data-slot="event-calendar-month-bar-overlay" class=class style=style>
                        {each_segment(shown, bar)}
                        {ghost}
                    </div>
                }
            })
        }
    }
}
