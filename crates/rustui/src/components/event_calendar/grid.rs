//! Vues graduées en heures : la semaine, le jour, quelques jours, et les ressources.

use super::agenda::each_segment;
use super::chip::{Chip, truthy};
use super::column::Column;
use super::ghost::{Columns, DayGhost};
use super::model::{CalendarView, DaySpan, EventCalendarResource, EventCalendarSegment, leaves, pack_lanes};
use super::store::{Board, EventCalendarDayHeader};
use crate::cn;
use crate::components::ScrollArea;
use crate::date::Date;
use crate::overlay::dom::{Slot, observe_size, set_scroll, set_style};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use send_wrapper::SendWrapper;

/// Vue graduée. Ses réglages remplacent ceux du calendrier.
#[derive(Clone, Copy)]
struct Grid {
    board: Board,
    view: CalendarView,
    /// Jours affichés.
    days: Memo<Vec<Date>>,
    /// Colonnes de la grille CSS.
    template: Memo<String>,
    hours: Memo<(i64, i64)>,
    interval: Memo<i64>,
    root: Slot,
    scroller: Slot,
}

/// Vue de la semaine, du jour ou de quelques jours, graduée en heures.
#[component]
pub fn EventCalendarTimeGrid(
    /// `Week`, `Day` ou `Days`. Les jours eux-mêmes suivent la vue du calendrier.
    #[prop(default = CalendarView::Week)]
    view: CalendarView,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Première heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    start_hour: MaybeProp<i64>,
    /// Dernière heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    end_hour: MaybeProp<i64>,
    /// Affiche la ligne des journées entières.
    #[prop(default = true)]
    all_day: bool,
    /// Pas de la marge et des lignes, en minutes. Par défaut, celui du calendrier.
    #[prop(into, optional)]
    interval: MaybeProp<i64>,
) -> impl IntoView {
    time_grid(view, class, start_hour, end_hour, all_day, interval)
}

/// Vue de la semaine : un [`EventCalendarTimeGrid`] réglé sur cette vue.
#[component]
pub fn EventCalendarWeekView(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Première heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    start_hour: MaybeProp<i64>,
    /// Dernière heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    end_hour: MaybeProp<i64>,
    /// Affiche la ligne des journées entières.
    #[prop(default = true)]
    all_day: bool,
    /// Pas de la marge et des lignes, en minutes. Par défaut, celui du calendrier.
    #[prop(into, optional)]
    interval: MaybeProp<i64>,
) -> impl IntoView {
    time_grid(CalendarView::Week, class, start_hour, end_hour, all_day, interval)
}

/// Vue d'un jour : un [`EventCalendarTimeGrid`] réglé sur cette vue.
#[component]
pub fn EventCalendarDayView(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Première heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    start_hour: MaybeProp<i64>,
    /// Dernière heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    end_hour: MaybeProp<i64>,
    /// Affiche la ligne des journées entières.
    #[prop(default = true)]
    all_day: bool,
    /// Pas de la marge et des lignes, en minutes. Par défaut, celui du calendrier.
    #[prop(into, optional)]
    interval: MaybeProp<i64>,
) -> impl IntoView {
    time_grid(CalendarView::Day, class, start_hour, end_hour, all_day, interval)
}

/// Vue de quelques jours : un [`EventCalendarTimeGrid`] réglé sur cette vue.
#[component]
pub fn EventCalendarDaysView(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Première heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    start_hour: MaybeProp<i64>,
    /// Dernière heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    end_hour: MaybeProp<i64>,
    /// Affiche la ligne des journées entières.
    #[prop(default = true)]
    all_day: bool,
    /// Pas de la marge et des lignes, en minutes. Par défaut, celui du calendrier.
    #[prop(into, optional)]
    interval: MaybeProp<i64>,
) -> impl IntoView {
    time_grid(CalendarView::Days, class, start_hour, end_hour, all_day, interval)
}

fn time_grid(
    view: CalendarView,
    class: MaybeProp<String>,
    start_hour: MaybeProp<i64>,
    end_hour: MaybeProp<i64>,
    all_day: bool,
    interval: MaybeProp<i64>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let days = Memo::new(move |_| {
        let all: Vec<Date> = board.days.get().0.iter().collect();
        if board.shows_weekends() || view == CalendarView::Day {
            return all;
        }
        let kept: Vec<Date> = all.iter().copied().filter(|day| !board.is_weekend(*day)).collect();
        // Quelques jours qui tombent tous sur un week-end restent affichés.
        if kept.is_empty() { all } else { kept }
    });
    let template = Memo::new(move |_| {
        format!("grid-template-columns:repeat({}, minmax(var(--ec-day-col-min,0px), 1fr))", days.with(Vec::len))
    });
    let grid = Grid::new(board, view, days, template, (start_hour, end_hour), interval);
    let header = move || days.get().into_iter().map(|day| day_header(board, view, day)).collect_view().into_any();
    let columns = move || days.get().into_iter().map(|day| grid.column(day, None).view()).collect_view().into_any();
    let bars = move || grid.all_day_bars().into_any();
    grid.shell("event-calendar-time-grid", class, all_day, header, bars, columns)
}

/// Vue d'un jour, avec une colonne par ressource.
#[component]
pub fn EventCalendarResourceView(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Première heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    start_hour: MaybeProp<i64>,
    /// Dernière heure affichée. Par défaut, celle du calendrier.
    #[prop(into, optional)]
    end_hour: MaybeProp<i64>,
    /// Affiche la ligne des journées entières.
    #[prop(default = true)]
    all_day: bool,
    /// Pas de la marge et des lignes, en minutes. Par défaut, celui du calendrier.
    #[prop(into, optional)]
    interval: MaybeProp<i64>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let resources = Memo::new(move |_| board.rules.resources.with(|all| leaves(all)));
    let days = Memo::new(move |_| vec![board.rules.zone.get().date(board.state.date.get())]);
    let template = Memo::new(move |_| {
        let count = resources.with(Vec::len).max(1);
        format!("grid-template-columns:repeat({count}, minmax(var(--ec-resource-col-min,8rem), 1fr))")
    });
    let grid = Grid::new(board, CalendarView::Resource, days, template, (start_hour, end_hour), interval);
    let header = move || {
        let class = move || {
            cn!(
                "min-w-0 truncate border-e px-2 py-1.5 text-center font-medium last:border-e-0",
                board.class(|classes| classes.resource_header)
            )
        };
        let one = move |resource: EventCalendarResource| {
            let content = match board.render.resource_header {
                Some(render) => render.run(resource),
                None => resource.title.into_any(),
            };
            view! { <div data-slot="event-calendar-resource-header" class=class>{content}</div> }
        };
        resources.get().into_iter().map(one).collect_view().into_any()
    };
    let each = move |draw: fn(Column) -> AnyView| {
        let day = days.with(|days| days[0]);
        let column = move |resource: EventCalendarResource| draw(grid.column(day, Some(resource)));
        resources.get().into_iter().map(column).collect_view().into_any()
    };
    let cells = move || {
        let cells = move || each(Column::all_day_cell);
        view! { <div class="grid min-w-0 flex-1" style=move || template.get()>{cells}</div> }.into_any()
    };
    grid.shell("event-calendar-resource-view", class, all_day, header, cells, move || each(Column::view))
}

impl Grid {
    fn new(
        board: Board,
        view: CalendarView,
        days: Memo<Vec<Date>>,
        template: Memo<String>,
        (start, end): (MaybeProp<i64>, MaybeProp<i64>),
        interval: MaybeProp<i64>,
    ) -> Self {
        Self {
            board,
            view,
            days,
            template,
            hours: Memo::new(move |_| {
                let (first, last) = board.rules.hours.get();
                (start.get().unwrap_or(first), end.get().unwrap_or(last))
            }),
            interval: Memo::new(move |_| interval.get().unwrap_or_else(|| board.look.interval.get()).clamp(5, 240)),
            root: Slot::new(),
            scroller: Slot::new(),
        }
    }

    fn column(self, day: Date, resource: Option<EventCalendarResource>) -> Column {
        let Self { board, view, hours, interval, .. } = self;
        let resource = resource.map(|one| StoredValue::new((one.id, one.title)));
        Column { board, view, day, resource, hours, interval }
    }

    /// En-tête, journées entières, puis la grille qui défile.
    fn shell(
        self,
        slot: &'static str,
        class: MaybeProp<String>,
        all_day: bool,
        header: impl Fn() -> AnyView + Send + Sync + 'static,
        all_day_body: impl Fn() -> AnyView,
        columns: impl Fn() -> AnyView + Copy + Send + Sync + 'static,
    ) -> impl IntoView {
        let Self { board, view, template, root, scroller, .. } = self;
        let look = board.look;
        self.scroll();
        let track = move || {
            view! {
                <div class="relative flex">
                    {self.gutter()}
                    <div class="grid min-w-0 flex-1" style=move || template.get()>
                        {columns}
                    </div>
                    {self.now_line()}
                </div>
            }
            .into_any()
        };
        let body = move || {
            if look.page_scroll.get() {
                return track();
            }
            let content = if look.native_scroll.get() {
                view! {
                    <div
                        data-slot="scroll-area-viewport"
                        data-ec-native-scroll=""
                        class="h-full overflow-y-auto"
                    >
                        {track()}
                    </div>
                }
                .into_any()
            } else {
                view! { <ScrollArea class="h-full">{track()}</ScrollArea> }.into_any()
            };
            view! { <div class="min-h-0 flex-1" {..scroller.capture()}>{content}</div> }.into_any()
        };
        let header_class = move || {
            cn!(
                "flex border-b pe-(--ec-scrollbar-w,0px)",
                if look.page_scroll.get() { "bg-background sticky top-(--ec-sticky-offset,0px) z-20" } else { "" },
                board.class(|classes| classes.time_grid_header)
            )
        };
        let class = move || {
            cn!(
                "flex flex-col border-t",
                if look.page_scroll.get() { "" } else { "min-h-0 flex-1 overflow-hidden" },
                board.class(|classes| classes.time_grid),
                class.get().unwrap_or_default()
            )
        };
        view! {
            <div
                data-slot=slot
                data-view=view.as_str()
                class=class
                style="--ec-hour-height:4rem"
                {..root.capture()}
            >
                <div class=header_class>
                    <div class="w-(--ec-gutter-width,4.5rem) shrink-0 border-e"></div>
                    <div class="grid min-w-0 flex-1" style=move || template.get()>
                        {header}
                    </div>
                </div>
                {all_day.then(|| self.all_day_section(all_day_body()))}
                {body}
            </div>
        }
    }

    /// Place la grille sur la première heure utile, et laisse le programme la faire défiler.
    fn scroll(self) {
        let Self { board, hours, interval, root, scroller, .. } = self;
        Effect::new(move |_| {
            let (start, interval) = (hours.get().0, interval.get());
            let first = board.look.scroll_to_hour.get();
            board.rules.zone.track();
            let Some(el) = scroller.get() else { return };
            let find =
                |selector: &str| -> Option<HtmlElement> { el.query_selector(selector).ok().flatten()?.dyn_into().ok() };
            let Some(viewport) = find("[data-slot=scroll-area-viewport]") else { return };
            let row = find("[data-slot=event-calendar-time-gutter] > div")
                .map(|row| row.get_bounding_client_rect().height())
                .filter(|height| *height > 0.0)
                .unwrap_or(64.0);
            let target = viewport.clone();
            let scroll_to = move |minutes: i64| {
                // L'étiquette de l'heure dépasse un peu au-dessus de sa ligne.
                let top = (minutes - start * 60) as f64 * row / interval as f64 - 12.0;
                set_scroll(&target, top.max(0.0));
            };
            scroll_to(first * 60);
            let scroll_to = SendWrapper::new(scroll_to);
            board.scroller.set_value(Some(Callback::new(move |minutes: i64| scroll_to(minutes))));
            on_cleanup(move || {
                board.scroller.try_set_value(None);
            });
            // Une barre de défilement qui prend de la place décale les colonnes : l'en-tête prend la même marge.
            let own = viewport.clone();
            let align = move || {
                if let Some(root) = root.peek() {
                    let width = own.offset_width() - own.client_width();
                    set_style(&root, "--ec-scrollbar-w", Some(&format!("{width}px")));
                }
            };
            align();
            observe_size(&viewport, align);
        });
    }

    /// Marge des heures.
    fn gutter(self) -> impl IntoView {
        let Self { board, days, hours, interval, .. } = self;
        let rules = board.rules;
        let slots = Memo::new(move |_| {
            let (start, end) = hours.get();
            let step = usize::try_from(interval.get()).unwrap_or(60);
            (start * 60..end * 60).step_by(step).collect::<Vec<i64>>()
        });
        let first = Memo::new(move |_| days.with(|days| days.first().copied()).unwrap_or_else(|| board.today.get()));
        let label = move |minute: i64| {
            let zone = rules.zone.get();
            let time = zone.midnight(first.get()).add_minutes(minute);
            if let Some(own) = board.render.time_gutter_slot.and_then(|render| render.run(time)) {
                return Some(own);
            }
            let labels = rules.labels.get();
            let pattern = if interval.get() % 60 == 0 { labels.time_gutter } else { labels.time_gutter_minute };
            // Rien à la première ligne : l'étiquette dépasserait en haut.
            let is_first = minute <= hours.get().0 * 60;
            (!is_first).then(|| zone.wall(time).format_in(pattern, rules.locale.get()).into_any())
        };
        let slot = move |minute: i64| {
            let class = move || {
                cn!("text-muted-foreground absolute end-2.5 -top-2", board.class(|classes| classes.time_gutter_label))
            };
            let height = move || format!("height:calc(var(--ec-hour-height) * {})", interval.get() as f64 / 60.0);
            let label = move || label(minute).map(|label| view! { <span class=class>{label}</span> });
            view! { <div class="relative" style=height>{label}</div> }
        };
        let class = move || {
            cn!("relative w-(--ec-gutter-width,4.5rem) shrink-0 border-e", board.class(|classes| classes.time_gutter))
        };
        view! {
            <div data-slot="event-calendar-time-gutter" class=class>
                {move || slots.get().into_iter().map(slot).collect_view()}
            </div>
        }
    }

    /// Trait du présent, plus marqué sur la colonne d'aujourd'hui.
    fn now_line(self) -> impl IntoView {
        const GUTTER: &str = "var(--ec-gutter-width, 4.5rem)";
        let Self { board, days, hours, .. } = self;
        let at = Memo::new(move |_| {
            let (today, (start, end)) = (board.today.get(), hours.get());
            let column = days.with(|days| days.iter().position(|day| *day == today))?;
            let minutes = board.now.get().minutes_since(board.rules.zone.get().midnight(today));
            let is_shown = board.shows_now() && minutes >= start * 60 && minutes <= end * 60;
            is_shown.then(|| (column, minutes as f64 / 60.0 - start as f64))
        });
        let line = move |column: usize| {
            let width = 100.0 / days.with(Vec::len).max(1) as f64;
            let style = format!(
                "left:calc({GUTTER} + (100% - {GUTTER}) * {});width:calc((100% - {GUTTER}) * {})",
                column as f64 * width / 100.0,
                width / 100.0
            );
            view! {
                <div class="bg-destructive/40 absolute start-(--ec-gutter-width,4.5rem) end-0 h-px"></div>
                <div class="absolute h-px" style=style>
                    <div class="bg-destructive absolute inset-x-0 top-0 h-px"></div>
                    <div class="bg-destructive absolute -start-1 top-0 size-1.5 -translate-y-1/2 rounded-full"></div>
                </div>
            }
        };
        move || {
            at.get().map(|(column, top)| {
                let (slot, content) = match board.render.now_indicator {
                    Some(render) => (None, render.run(board.now.get())),
                    None => (Some("event-calendar-now-indicator"), line(column).into_any()),
                };
                view! {
                    <div
                        data-slot=slot
                        class="pointer-events-none absolute inset-x-0 z-40"
                        style=format!("top:calc(var(--ec-hour-height) * {top})")
                    >
                        {content}
                    </div>
                }
            })
        }
    }

    /// Ligne des journées entières.
    fn all_day_section(self, body: AnyView) -> impl IntoView {
        let Self { board, days, .. } = self;
        let label = move || {
            cn!(
                "text-muted-foreground w-(--ec-gutter-width,4.5rem) shrink-0 border-e ps-2 pe-2.5 pt-1.5",
                board.class(|classes| classes.all_day_label)
            )
        };
        let content = match board.render.all_day_section {
            Some(render) => (move || {
                let (index, days) = (board.index.get(), days.get());
                let segments = days.iter().flat_map(|day| index.day(*day).all_day).collect();
                render.run((days, segments))
            })
            .into_any(),
            None => view! {
                <div class=label>
                    <span class="flex h-[calc(var(--ec-month-bar-h,1.625rem)-0.125rem)] items-center justify-end">
                        {move || board.rules.labels.get().all_day}
                    </span>
                </div>
                {body}
            }
            .into_any(),
        };
        let class =
            move || cn!("flex border-b pe-(--ec-scrollbar-w,0px)", board.class(|classes| classes.all_day_section));
        view! { <div data-slot="event-calendar-all-day-section" class=class>{content}</div> }
    }

    /// Cases des journées entières, et les barres continues posées dessus.
    fn all_day_bars(self) -> impl IntoView {
        const BAR: &str = "h-[calc(var(--ec-month-bar-h,1.625rem)-0.125rem)]";
        let Self { board, view, days, template, .. } = self;
        let bars = Memo::new(move |_| {
            let (index, days) = (board.index.get(), days.get());
            let segments: Vec<EventCalendarSegment> = days.iter().flat_map(|day| index.day(*day).all_day).collect();
            pack_lanes(&segments, |day| days.iter().position(|own| *own == day))
        });
        let lanes =
            Memo::new(move |_| bars.with(|bars| bars.iter().map(|bar| bar.place.lane + 1).max().unwrap_or_default()));
        let ghost = Memo::new(move |_| {
            let (zone, days) = (board.rules.zone.get(), days.get());
            let row = DaySpan { start: *days.first()?, end: days.last()?.add_days(1) };
            board.drag.with(|drag| DayGhost::new(drag.as_ref().filter(|drag| drag.by_day)?, &days, row, zone))
        });
        // L'évènement qu'on tire garde sa ligne. Celui qui vient de la grille en prend une nouvelle.
        let ghost_lane = move |ghost: &DayGhost| {
            let own = |bar: &&EventCalendarSegment| bar.occurrence.key == ghost.drag.occurrence.key;
            bars.with(|bars| bars.iter().find(own).map(|bar| bar.place.lane)).unwrap_or_else(|| lanes.get())
        };
        let style = move || {
            let needed = ghost.with(|ghost| ghost.as_ref().map_or(0, |ghost| ghost_lane(ghost) + 1));
            let rows = lanes.get().max(needed).max(1);
            format!("{};min-height:calc({rows} * var(--ec-month-bar-h, 1.625rem) + 0.625rem)", template.get())
        };
        let class = move || cn!("pointer-events-auto min-w-0 px-1", board.class(|classes| classes.month_bar));
        let bar = move |segment: Signal<EventCalendarSegment>| {
            let chip_class = Signal::stored(BAR.to_string());
            let chip = Chip { board, view, segment, class: chip_class, is_preview: false, keeps_focus: false };
            let style = move || {
                let place = segment.with(|bar| bar.place);
                Columns { first: place.column, count: place.span }.style(0, place.lane)
            };
            view! { <div class=class style=style>{chip.view()}</div> }
        };
        let shadow = move || {
            ghost.get().map(|ghost| {
                let style = ghost.columns.style(0, ghost_lane(&ghost));
                let class = cn!("min-w-0 px-1", board.class(|classes| classes.month_bar));
                view! { <div aria-hidden="true" class=class style=style>{ghost.view(board, view, BAR)}</div> }
            })
        };
        let is_empty = Memo::new(move |_| bars.with(Vec::is_empty) && ghost.with(Option::is_none));
        let overlay = move || {
            (!is_empty.get()).then(|| {
                let style = move || format!("{};grid-auto-rows:var(--ec-month-bar-h, 1.625rem)", template.get());
                view! {
                    <div
                        data-slot="event-calendar-all-day-bar-overlay"
                        class="pointer-events-none absolute inset-x-0 top-0 grid pt-1.5"
                        style=style
                    >
                        {each_segment(bars, bar)}
                        {shadow}
                    </div>
                }
            })
        };
        view! {
            <div class="relative min-w-0 flex-1">
                <div class="grid h-full" style=style>
                    {move || {
                        days.get().into_iter().map(|day| self.column(day, None).all_day_cell()).collect_view()
                    }}
                </div>
                {overlay}
            </div>
        }
    }
}

fn day_header(board: Board, view: CalendarView, day: Date) -> impl IntoView {
    let rules = board.rules;
    let is_today = Memo::new(move |_| board.today.get() == day);
    let content = match board.render.day_header {
        Some(render) => render.run(EventCalendarDayHeader { day, view, is_today: is_today.into() }),
        None => (move || day.format_in(rules.labels.get().time_grid_day_header, rules.locale.get())).into_any(),
    };
    let class = move || {
        cn!(
            "data-today:text-primary min-w-0 truncate border-e px-2 py-1.5 font-medium last:border-e-0",
            if is_today.get() { board.look.today_class.get().unwrap_or_default() } else { String::new() }
        )
    };
    view! {
        <div data-slot="event-calendar-day-header" data-today=truthy(move || is_today.get()) class=class>
            {content}
        </div>
    }
}
