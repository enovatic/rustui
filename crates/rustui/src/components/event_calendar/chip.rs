//! Un évènement, dans toutes les vues : sélection, clics, gestes et infobulle.

use super::gesture::Gesture;
use super::labels::EventCalendarLabels;
use super::model::{CalendarView, EventCalendarSegment, is_bar};
use super::store::{Board, EventCalendarDrag, EventCalendarEventState};
use crate::components::{Tooltip, TooltipContent, TooltipProvider, TooltipTrigger};
use crate::icons::{Icon, lucide};
use crate::overlay::parts::{Text, fixed, own_class};
use crate::schedule::Occurrence;
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{FocusEvent, MouseEvent, PointerEvent};

/// Couleurs d'évènement lisibles sur fond clair comme sur fond sombre : le nom, puis la valeur CSS.
pub const EVENT_CALENDAR_COLORS: [(&str, &str); 10] = [
    ("Blue", "var(--color-blue-500)"),
    ("Emerald", "var(--color-emerald-500)"),
    ("Violet", "var(--color-violet-500)"),
    ("Rose", "var(--color-rose-500)"),
    ("Amber", "var(--color-amber-500)"),
    ("Cyan", "var(--color-cyan-500)"),
    ("Orange", "var(--color-orange-500)"),
    ("Pink", "var(--color-pink-500)"),
    ("Teal", "var(--color-teal-500)"),
    ("Indigo", "var(--color-indigo-500)"),
];

/// Classes qui estompent la fin d'un texte trop long, plus lisible que des points de suspension dans une colonne étroite.
/// À employer dans le contenu donné par `render_event`.
pub const EVENT_CALENDAR_FADE_TRUNCATE: &str = "w-full truncate @max-[10rem]:text-clip @max-[10rem]:[mask-image:linear-gradient(to_right,#000_calc(100%-0.75rem),transparent)] @max-[10rem]:rtl:[mask-image:linear-gradient(to_left,#000_calc(100%-0.75rem),transparent)]";

/// Créneau en cours de tracé.
pub(super) mod draft {
    pub const BOX: &str = "rounded-sm border border-dashed border-primary/40 bg-primary/5";
    pub const SEGMENT: &str = "border-y border-dashed border-primary/40";
    pub const START: &str = "rounded-s-sm border-s";
    pub const END: &str = "rounded-e-sm border-e";
    pub const SURFACE: &str = "bg-primary/5";
    pub const LABEL: &str = "text-primary truncate px-1 py-0.5 text-[0.6875rem] leading-none font-medium";
}

/// Classes du repère laissé dans la grille pendant un geste.
pub(super) fn ghost_class(is_move: bool, valid: bool) -> &'static str {
    match (is_move, valid) {
        (true, true) => "rounded-sm border border-dashed border-(--ec-event-color)/50 bg-(--ec-event-color)/8",
        (true, false) => "rounded-sm border border-dashed border-destructive/70 bg-destructive/10",
        (false, true) => "rounded-sm border border-dashed border-(--ec-event-color)/70 overflow-hidden",
        (false, false) => "rounded-sm border border-dashed overflow-hidden border-destructive/70",
    }
}

/// Attribut présent et vide de sens, écrit `true` comme le fait React.
pub(super) fn truthy(on: impl Fn() -> bool + Send + Sync + 'static) -> Text {
    Signal::derive(move || on().then(|| "true".to_string()))
}

/// Variable CSS qui porte la couleur d'un évènement.
pub(super) fn color_var(color: Option<&str>) -> String {
    format!("--ec-event-color:{}", color.unwrap_or("var(--color-primary)"))
}

/// Occurrence telle qu'elle serait après le geste.
pub(super) fn moved(drag: &EventCalendarDrag, all_day: bool) -> Occurrence {
    let mut one = drag.occurrence.clone();
    (one.start, one.end) = (drag.start, drag.end);
    if one.event.all_day != all_day {
        let mut event = (*one.event).clone();
        event.all_day = all_day;
        one.event = std::sync::Arc::new(event);
    }
    one
}

/// Évènement du calendrier, à afficher dans un contenu personnalisé, par exemple la liste ouverte par « +N ».
#[component]
pub fn EventCalendarEvent(
    #[prop(into)] segment: Signal<EventCalendarSegment>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Vue dont il prend l'apparence. Par défaut, celle qui est affichée.
    #[prop(optional)]
    view: Option<CalendarView>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let view = view.unwrap_or_else(|| board.view.get_untracked());
    Chip { board, view, segment, class: own_class(class), is_preview: false, keeps_focus: false }.view()
}

/// De quoi dessiner un évènement.
#[derive(Clone, Copy)]
pub(super) struct Chip {
    pub board: Board,
    pub view: CalendarView,
    pub segment: Signal<EventCalendarSegment>,
    pub class: Signal<String>,
    /// Copie inerte, montrée pendant qu'on tire un bord.
    pub is_preview: bool,
    /// Retient qu'il a le focus, pour le rendre à l'élément qui le remplace après un déplacement.
    pub keeps_focus: bool,
}

/// Ce qu'un évènement affiche, calculé une fois pour toutes ses parties.
#[derive(Clone, Copy)]
struct Facts {
    occurrence: Memo<Occurrence>,
    title: Memo<String>,
    time: Memo<String>,
    all_day: Memo<bool>,
    repeats: Memo<bool>,
    /// Contient le début, puis la fin de l'occurrence.
    ends: Memo<(bool, bool)>,
    is_selected: Memo<bool>,
    is_dragging: Memo<bool>,
    /// Barre qui couvre une ou plusieurs journées, sinon bloc placé à son heure.
    is_bar: Memo<bool>,
    /// Le titre au-dessus des horaires, quand la hauteur le permet.
    is_stacked: Memo<bool>,
}

impl Chip {
    fn facts(self) -> Facts {
        let Self { board, view, segment, is_preview, .. } = self;
        let occurrence = Memo::new(move |_| segment.with(|segment| segment.occurrence.clone()));
        let all_day = Memo::new(move |_| occurrence.with(|one| one.event.all_day));
        let bar = Memo::new(move |_| {
            let zone = board.rules.zone.get();
            occurrence.with(|one| is_bar(one, zone))
        });
        Facts {
            occurrence,
            all_day,
            title: Memo::new(move |_| occurrence.with(|one| one.event.title.clone())),
            time: Memo::new(move |_| occurrence.with(|one| board.event_time(one.range(), one.event.all_day))),
            repeats: Memo::new(move |_| occurrence.with(Occurrence::is_recurring)),
            ends: Memo::new(move |_| segment.with(|segment| (segment.is_start, segment.is_end))),
            is_selected: Memo::new(move |_| {
                let selection = board.state.selection.get();
                !is_preview && occurrence.with(|one| selection.keys.contains(&one.key))
            }),
            is_dragging: Memo::new(move |_| {
                let same = |drag: &EventCalendarDrag| occurrence.with(|one| one.key == drag.occurrence.key);
                !is_preview && board.drag.with(|drag| drag.as_ref().is_some_and(same))
            }),
            is_bar: bar,
            is_stacked: Memo::new(move |_| {
                let minutes = segment.with(|segment| segment.end_minute() - segment.start_minute());
                view.has_hours() && !bar.get() && minutes >= board.look.compact_minutes.get()
            }),
        }
    }

    fn is_interactive(self) -> bool {
        self.view != CalendarView::Agenda && !self.is_preview
    }

    pub fn view(self) -> AnyView {
        let facts = self.facts();
        if self.is_preview {
            return self.element(facts, Signal::stored(false)).view(Some(self.inside(facts)));
        }
        let tooltip = Memo::new(move |_| self.board.look.event_tooltip.get());
        (move || match tooltip.get() {
            None => self.element(facts, Signal::stored(true)).view(Some(self.inside(facts))),
            Some(options) => self.with_tooltip(facts, options).into_any(),
        })
        .into_any()
    }

    fn with_tooltip(self, facts: Facts, options: super::options::EventCalendarTooltip) -> impl IntoView {
        let board = self.board;
        let state = self.state(facts);
        let own = move || board.render.event_tooltip.and_then(|render| render.run(state));
        let content = move || own().unwrap_or_else(|| self.label(facts).into_any());
        let class = Signal::derive(move || board.class(|classes| classes.event_tooltip).to_string());
        view! {
            <TooltipProvider delay=options.delay>
                <Tooltip>
                    <TooltipTrigger render=self.element(facts, Signal::stored(false))>
                        {self.inside(facts)()}
                    </TooltipTrigger>
                    <TooltipContent side=options.side class=class>
                        {content}
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        }
    }

    fn label(self, facts: Facts) -> String {
        (self.board.rules.labels.get().event_label)(&facts.title.get(), &facts.time.get())
    }

    fn state(self, facts: Facts) -> EventCalendarEventState {
        EventCalendarEventState {
            segment: self.segment,
            view: self.view,
            is_dragging: facts.is_dragging.into(),
            is_selected: facts.is_selected.into(),
        }
    }

    fn element(self, facts: Facts, has_title: Signal<bool>) -> As {
        let Self { board, view, segment, is_preview, keeps_focus, .. } = self;
        let Facts { occurrence, ends, is_selected, is_dragging, .. } = facts;
        let interactive = self.is_interactive();
        let name = move || {
            let labels: EventCalendarLabels = board.rules.labels.get();
            let (start, end) = ends.get();
            Some((labels.event_name)(&labels, &facts.title.get(), &facts.time.get(), !start || !end))
        };
        let class = move || {
            let (start, end) = ends.get();
            let look = if view == CalendarView::Agenda {
                "gap-3 rounded-md text-sm".to_string()
            } else {
                cn!(
                    "@container gap-1.5 rounded-sm px-1.5 py-1 leading-normal",
                    "bg-(--ec-event-color)/15 hover:bg-(--ec-event-color)/25",
                    "dark:bg-(--ec-event-color)/20 dark:hover:bg-(--ec-event-color)/30",
                    "inset-ring inset-ring-(--ec-event-color)/15",
                    "transition-[background-color,box-shadow] duration-150",
                    "data-dragging:opacity-40",
                    "data-selected:bg-(--ec-event-color)/30 data-selected:inset-ring-(--ec-event-color)/40",
                    if start { "" } else { "rounded-s-none" },
                    if end { "" } else { "rounded-e-none" }
                )
            };
            cn!(
                "group/ec-event text-foreground relative flex w-full min-w-0 cursor-pointer touch-none items-center overflow-hidden text-start select-none",
                "focus-visible:ring-ring/50 outline-none focus-visible:ring-2",
                if is_preview { "pointer-events-none" } else { "" },
                look,
                board.class(|classes| classes.event),
                self.class.get()
            )
        };
        let when = |on: bool, value: &'static str| if on { fixed(value) } else { Signal::stored(None) };
        let label = move || Some(self.label(facts)).filter(|label| has_title.get() && !label.is_empty());
        let render = As::button()
            .slot("event-calendar-event")
            .class(Signal::derive(class))
            .attrs([
                ("type", fixed("button")),
                ("data-view", fixed(view.as_str())),
                ("data-all-day", truthy(move || facts.all_day.get())),
                ("data-recurring", truthy(move || facts.repeats.get())),
                ("data-selected", truthy(move || is_selected.get())),
                ("data-dragging", truthy(move || is_dragging.get())),
                ("data-preview", when(is_preview, "true")),
                ("data-past", truthy(move || occurrence.with(|one| one.end) < board.now.get())),
                ("title", Signal::derive(label)),
                ("aria-label", Signal::derive(name)),
                ("aria-pressed", Signal::derive(move || interactive.then(|| is_selected.get().to_string()))),
                ("aria-hidden", when(is_preview, "true")),
                ("tabindex", when(is_preview, "-1")),
                ("style", Signal::derive(move || Some(occurrence.with(|one| color_var(one.event.color.as_deref()))))),
            ])
            .on(ev::pointerdown, move |ev: PointerEvent| {
                ev.stop_propagation();
                board.gestures.mark_press();
                if interactive {
                    board.begin(Gesture::Move(occurrence.get_untracked()), &ev);
                }
            })
            .on(ev::click, move |ev: MouseEvent| {
                ev.stop_propagation();
                if board.gestures.just_ended() {
                    return;
                }
                let one = occurrence.get_untracked();
                let key = one.key.clone();
                // L'appelant passe d'abord : il peut empêcher la sélection avec `prevent_default`.
                if let Some(click) = board.on.event_click {
                    click.run((one, ev.clone()));
                }
                if !ev.default_prevented() && interactive {
                    board.select_event(&key, false);
                }
            })
            .on(ev::dblclick, move |ev: MouseEvent| {
                ev.stop_propagation();
                if let Some(click) = board.on.event_double_click {
                    click.run((occurrence.get_untracked(), ev));
                }
            });
        if !keeps_focus {
            return render;
        }
        render
            .on(ev::focus, move |ev: FocusEvent| {
                if let Some(el) = crate::overlay::dom::current_of(&ev) {
                    let (event, index) =
                        segment.with_untracked(|one| (one.occurrence.event.id.clone(), one.occurrence.index));
                    let focused = super::store::Focused { el, event, index };
                    board.focused.set_value(Some(send_wrapper::SendWrapper::new(focused)));
                }
            })
            .on(ev::blur, move |ev: FocusEvent| {
                // Un élément que le calendrier retire perd aussi le focus, juste avant de quitter la page : celui-là est à
                // rendre, d'où l'attente.
                let Some(el) = crate::overlay::dom::current_of(&ev) else { return };
                crate::overlay::dom::microtask(move || {
                    let is_gone = move |one: &super::store::Focused| one.el == el && el.is_connected();
                    if board.focused.try_with_value(|one| one.as_ref().is_some_and(|one| is_gone(one))) == Some(true) {
                        board.focused.set_value(None);
                    }
                });
            })
    }

    // -------------------------------------------------------------- contenu

    fn inside(self, facts: Facts) -> Children {
        let board = self.board;
        let state = self.state(facts);
        let own = match self.view {
            CalendarView::Agenda => board.render.agenda_event,
            _ => board.render.event,
        };
        let content = move || {
            own.and_then(|render| render.run(state)).unwrap_or_else(|| match self.view {
                CalendarView::Agenda => self.agenda_row(facts).into_any(),
                _ => self.content(facts).into_any(),
            })
        };
        Box::new(move || view! { {content} {self.handles(facts)} }.into_any())
    }

    fn content(self, facts: Facts) -> impl IntoView {
        let Self { board, view, .. } = self;
        let Facts { occurrence, title, time, is_stacked, is_bar, ends, .. } = facts;
        let rules = board.rules;
        let dot = move || {
            (!view.has_hours() || is_bar.get()).then(|| {
                view! {
                    <span
                        aria-hidden="true"
                        data-slot="event-calendar-event-dot"
                        class="-me-0.5 size-1.5 shrink-0 rounded-full bg-(--ec-event-color)"
                    ></span>
                }
            })
        };
        let repeat = move || {
            facts
                .repeats
                .get()
                .then(|| view! { <Icon icon=lucide::REPEAT_ICON class="size-2.5 shrink-0 opacity-70" /> })
        };
        let cut = move || if is_stacked.get() { EVENT_CALENDAR_FADE_TRUNCATE } else { "truncate" };
        // Dans une case du mois, l'heure de début suffit. Ailleurs, les horaires complets.
        let start = move || {
            let at = occurrence.with(|one| rules.zone.get().wall(one.start));
            at.format_in(rules.labels.get().event_time, rules.locale.get())
        };
        let hours = move || {
            (!facts.all_day.get() && ends.get().0).then(|| {
                if view == CalendarView::Month {
                    view! { <span class="text-muted-foreground shrink-0">{start}</span> }.into_any()
                } else {
                    view! {
                        <span class=move || {
                            cn!("text-muted-foreground hidden @[8rem]:inline", cut())
                        }>{move || time.get()}</span>
                    }
                    .into_any()
                }
            })
        };
        view! {
            {dot}
            {repeat}
            <span class=move || cn!("font-medium", cut())>{move || title.get()}</span>
            {hours}
        }
    }

    /// Ligne de l'agenda : les horaires du jour, une pastille et le titre.
    fn agenda_row(self, facts: Facts) -> impl IntoView {
        let Self { board, segment, .. } = self;
        let rules = board.rules;
        let time = move || {
            let (labels, zone, locale) = (rules.labels.get(), rules.zone.get(), rules.locale.get());
            if facts.all_day.get() {
                return labels.all_day.to_string();
            }
            let day = segment.with(|segment| segment.day);
            let (midnight, next) = (zone.midnight(day), zone.midnight(day.add_days(1)));
            let (start, end) = facts.occurrence.with(|one| (one.start, one.end));
            let hour = |at| zone.wall(at).format_in(labels.event_time, locale);
            match (start < midnight, end > next) {
                (true, true) => labels.all_day.to_string(),
                (false, true) => (labels.time_from)(&hour(start)),
                (true, false) => (labels.time_until)(&hour(end)),
                (false, false) => facts.time.get(),
            }
        };
        let repeat = move || {
            let class = "text-muted-foreground size-2.5 shrink-0";
            facts.repeats.get().then(|| view! { <Icon icon=lucide::REPEAT_ICON class=class /> })
        };
        view! {
            <span class="text-muted-foreground w-40 shrink-0 truncate tabular-nums">{time}</span>
            <span
                aria-hidden="true"
                data-slot="event-calendar-agenda-dot"
                class="size-2 shrink-0 rounded-full bg-(--ec-event-color)"
            ></span>
            <span class="truncate text-sm">{move || facts.title.get()}</span>
            {repeat}
        }
    }

    /// Poignées des bords que l'évènement permet de tirer.
    fn handles(self, facts: Facts) -> impl IntoView {
        let Self { board, view, .. } = self;
        let Facts { occurrence, ends, is_bar, .. } = facts;
        let can_resize = Memo::new(move |_| {
            let event = |one: &Occurrence| !one.event.read_only && one.event.resizable;
            self.is_interactive() && board.state.interactions.get().resize && occurrence.with(event)
        });
        move || {
            can_resize.get().then(|| {
                let (start, end) = ends.get();
                let is_upright = view.has_hours() && !is_bar.get();
                let handle = move |at_start: bool| handle(board, occurrence, is_upright, at_start);
                // Dans la vue du mois, un évènement d'un seul jour n'a pas de bord à tirer.
                let has_edges = is_upright || is_bar.get();
                view! {
                    {(has_edges && start).then(|| handle(true))}
                    {(has_edges && end).then(|| handle(false))}
                }
            })
        }
    }
}

fn handle(board: Board, occurrence: Memo<Occurrence>, is_upright: bool, at_start: bool) -> impl IntoView {
    let side = match (is_upright, at_start) {
        (true, true) => "inset-x-1 top-0 h-1.5 cursor-ns-resize",
        (true, false) => "inset-x-1 bottom-0 h-1.5 cursor-ns-resize",
        (false, true) => "inset-y-0 start-0 w-2 cursor-ew-resize",
        (false, false) => "inset-y-0 end-0 w-2 cursor-ew-resize",
    };
    let class = move || {
        cn!(
            "absolute flex items-center justify-center opacity-0 transition-opacity duration-150 group-hover/ec-event:opacity-100",
            side,
            board.class(|classes| classes.resize_handle)
        )
    };
    let grip = move || {
        cn!(
            "bg-foreground/40 rounded-full",
            if is_upright { "h-0.5 w-2.5" } else { "h-2.5 w-0.5" },
            board.class(|classes| classes.resize_grip)
        )
    };
    let pressed = move |ev: PointerEvent| {
        if ev.button() == 0 {
            ev.stop_propagation();
            ev.prevent_default();
            board.begin(Gesture::Resize(occurrence.get_untracked(), at_start), &ev);
        }
    };
    view! {
        <span
            data-slot="event-calendar-resize-handle"
            data-edge=if at_start { "start" } else { "end" }
            class=class
            on:pointerdown=pressed
        >
            <span aria-hidden="true" data-slot="event-calendar-resize-grip" class=grip></span>
        </span>
    }
}
