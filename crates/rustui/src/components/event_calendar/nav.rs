//! Barre du haut : aujourd'hui, vue, période précédente et suivante, titre.

use super::chip::truthy;
use super::model::CalendarView;
use super::options::EventCalendarNavTooltips;
use super::store::Board;
use crate::components::tooltip::{TooltipArea, tooltip_area};
use crate::components::{
    ButtonSize, Calendar, CalendarSelection, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuTrigger, Popover, PopoverContent, PopoverTrigger, Tooltip, TooltipContent,
    TooltipProvider, TooltipTrigger, button_variants,
};
use crate::icons::{Icon, lucide};
use crate::overlay::parts::own_class;
use crate::{Align, As, DateRange, cn};
use leptos::prelude::*;

/// Bouton de la barre, à l'apparence choisie sur le calendrier.
fn nav_button(board: Board, slot: &'static str, icon: bool) -> As {
    let look = board.look;
    let class = move || {
        let size = match (look.nav_size.get(), icon) {
            (ButtonSize::Sm, true) => ButtonSize::IconSm,
            (_, true) => ButtonSize::Icon,
            (size, false) => size,
        };
        cn!(button_variants(Some(look.nav_variant.get()), Some(size)), board.class(|classes| classes.nav_button))
    };
    As::button().base(Signal::derive(class)).slot(slot).attr("type", "button").attr("tabindex", "0")
}

fn hint_class(board: Board) -> Signal<String> {
    Signal::derive(move || board.class(|classes| classes.nav_tooltip).to_string())
}

/// Bouton et son infobulle. `hint` vide : pas d'infobulle.
fn hinted(board: Board, render: As, hint: Option<Signal<String>>, children: Children) -> AnyView {
    let EventCalendarNavTooltips { shown, side, .. } = board.look.nav_tooltips.get_untracked();
    let Some(hint) = hint.filter(|_| shown) else { return render.view(Some(children)) };
    view! {
        <Tooltip>
            <TooltipTrigger render=render>{children()}</TooltipTrigger>
            <TooltipContent side=side class=hint_class(board)>{move || hint.get()}</TooltipContent>
        </Tooltip>
    }
    .into_any()
}

/// Revient à aujourd'hui. Son infobulle donne la date du jour.
#[component]
pub fn EventCalendarNavToday(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte de l'infobulle, à la place de la date du jour.
    #[prop(into, optional)]
    tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let labels = board.rules.labels;
    let render = nav_button(board, "event-calendar-nav-today", false)
        .class(own_class(class))
        .attrs([("data-active", truthy(move || board.is_current()))])
        .on_click(move || board.go_to(board.clock()));
    let today = Signal::derive(move || board.today.get().format_in(labels.get().day_title, board.rules.locale.get()));
    let children = children.unwrap_or_else(|| Box::new(move || (move || labels.get().today).into_any()));
    hinted(board, render, (!no_tooltip).then(|| tooltip.unwrap_or(today)), children)
}

/// Période précédente.
#[component]
pub fn EventCalendarNavPrevious(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    arrow(-1, "event-calendar-nav-prev", class, tooltip, no_tooltip, children)
}

/// Période suivante.
#[component]
pub fn EventCalendarNavNext(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    arrow(1, "event-calendar-nav-next", class, tooltip, no_tooltip, children)
}

fn arrow(
    step: i32,
    slot: &'static str,
    class: MaybeProp<String>,
    tooltip: Option<Signal<String>>,
    no_tooltip: bool,
    children: Option<Children>,
) -> AnyView {
    let board = expect_context::<Board>();
    let labels = board.rules.labels;
    let name = Signal::derive(move || {
        let labels = labels.get();
        if step < 0 { labels.previous } else { labels.next }.to_string()
    });
    let render = nav_button(board, slot, true)
        .class(own_class(class))
        .attr("aria-label", name)
        .on_click(move || board.step(step));
    let icon = if step < 0 { lucide::CHEVRON_LEFT_ICON } else { lucide::CHEVRON_RIGHT_ICON };
    let children = children.unwrap_or_else(|| Box::new(move || view! { <Icon icon=icon class="size-4" /> }.into_any()));
    hinted(board, render, (!no_tooltip).then(|| tooltip.unwrap_or(name)), children)
}

/// Titre de la période affichée.
#[component]
pub fn EventCalendarTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Met en forme le titre, reçu en texte.
    #[prop(into, optional)]
    format: Option<Callback<String, String>>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let title = Memo::new(move |_| board.title());
    view! {
        <div
            data-slot="event-calendar-title"
            aria-live="polite"
            class=move || {
                cn!(
                    "min-w-0 truncate text-sm font-semibold",
                    board.class(|classes| classes.title),
                    class.get().unwrap_or_default()
                )
            }
        >
            {move || match format {
                Some(format) => format.run(title.get()),
                None => title.get(),
            }}
        </div>
    }
}

/// Menu des vues.
#[component]
pub fn EventCalendarViewSwitcher(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let labels = board.rules.labels;
    let select_view = Signal::derive(move || labels.get().select_view.to_string());
    let hint = tooltip.unwrap_or(select_view);
    let EventCalendarNavTooltips { shown, side, .. } = board.look.nav_tooltips.get_untracked();
    let (open, tip) = (RwSignal::new(false), RwSignal::new(false));
    let children = children.unwrap_or_else(|| {
        Box::new(move || {
            view! {
                {move || labels.get().view_name(board.view.get(), board.state.day_count.get())}
                <Icon icon=lucide::CHEVRON_DOWN_ICON class="size-4 opacity-60" />
            }
            .into_any()
        })
    });
    let trigger = move || {
        let render = nav_button(board, "event-calendar-view-switcher", false)
            .class(Signal::derive(move || cn!("gap-1", class.get().unwrap_or_default())))
            .attr("aria-label", select_view);
        view! { <DropdownMenuTrigger render=tooltip_area(render, TooltipArea::hover())>{children()}</DropdownMenuTrigger> }
    };
    let part = move |of: fn(super::EventCalendarClasses) -> Option<&'static str>, own: &'static str| {
        Signal::derive(move || cn!(own, board.class(of)))
    };
    let choice = move |view: CalendarView, count: Option<i64>| {
        let is_active = move || board.view.get() == view && count.is_none_or(|n| board.state.day_count.get() == n);
        let key = move || match count {
            Some(count) => count.to_string(),
            None => labels.get().view_shortcuts[view as usize].to_string(),
        };
        let shortcut = move || {
            board.look.shortcuts.get().then(|| {
                let class = part(
                    |classes| classes.view_shortcut,
                    "text-muted-foreground ms-auto inline-flex size-5 shrink-0 items-center justify-center rounded-sm border font-sans text-xs",
                );
                view! { <kbd data-slot="event-calendar-view-shortcut" class=class>{key}</kbd> }
            })
        };
        view! {
            <DropdownMenuItem
                attr:data-active=move || is_active().then_some("true")
                on:click=move |_| {
                    open.set(false);
                    board.set_view(view, count);
                }
            >
                {move || labels.get().view_name(view, count.unwrap_or_default())}
                {shortcut}
            </DropdownMenuItem>
        }
    };
    let choices = move || {
        let of = |view: CalendarView| match view {
            CalendarView::Days => board.look.day_count_presets.get().into_iter().map(|n| (view, Some(n))).collect(),
            _ => vec![(view, None)],
        };
        let views = board.rules.views.get().into_iter().flat_map(of);
        views.map(|(view, count)| choice(view, count)).collect_view()
    };
    view! {
        <DropdownMenu
            open=open
            on_open_change=move |next: bool| {
                open.set(next);
                if next {
                    tip.set(false);
                }
            }
        >
            // Réservée au survol : le focus qui revient sur le bouton après le menu ne doit pas la rouvrir.
            <Tooltip
                open=Signal::derive(move || tip.get() && !open.get())
                on_open_change=move |next: bool| tip.set(next)
            >
                {trigger()}
                {(!no_tooltip && shown)
                    .then(|| {
                        view! {
                            <TooltipContent side=side class=hint_class(board)>
                                {move || hint.get()}
                            </TooltipContent>
                        }
                    })}
            </Tooltip>
            <DropdownMenuContent class=part(|classes| classes.view_switcher_content, "min-w-44")>
                <DropdownMenuGroup>
                    <DropdownMenuLabel class=part(
                        |classes| classes.view_switcher_label,
                        "text-muted-foreground font-normal",
                    )>{move || labels.get().select_view}</DropdownMenuLabel>
                    {choices}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// Bouton qui ouvre un calendrier pour aller à une date. La semaine, les vues de plusieurs jours et l'agenda y
/// apparaissent en période.
#[component]
pub fn EventCalendarDatePicker(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Montre toujours la période affichée, ou toujours un seul jour. Par défaut, selon la vue.
    #[prop(into, optional)]
    range: MaybeProp<bool>,
    /// Texte de l'infobulle. Sans lui, il n'y en a pas.
    #[prop(into, optional)]
    tooltip: Option<Signal<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let rules = board.rules;
    let open = RwSignal::new(false);
    let by_range = [CalendarView::Week, CalendarView::Days, CalendarView::Agenda];
    let is_range = Memo::new(move |_| range.get().unwrap_or_else(|| by_range.contains(&board.view.get())));
    let day = Signal::derive(move || Some(rules.zone.get().date(board.state.date.get())));
    let shown = Signal::derive(move || {
        let active = board.days.get().1;
        Some(DateRange::new(active.start, active.end.add_days(-1)))
    });
    let mode = move || if is_range.get() { "range" } else { "single" };
    let render = nav_button(board, "event-calendar-date-picker", true)
        .class(own_class(class))
        .attr("data-mode", Signal::derive(move || mode().to_string()))
        .attr("aria-label", Signal::derive(move || rules.labels.get().go_to_date.to_string()));
    let choose = move |date: crate::Date| {
        board.go_to(rules.zone.get_untracked().midnight(date));
        open.set(false);
    };
    let content = Signal::derive(move || cn!("w-auto p-0!", board.class(|classes| classes.date_picker_content)));
    let icon = || view! { <Icon icon=lucide::CALENDAR_ICON class="size-4" /> }.into_any();
    let children = children.unwrap_or_else(|| Box::new(icon));
    let tips = board.look.nav_tooltips.get_untracked();
    let trigger = match tooltip.filter(|_| tips.shown) {
        None => view! { <PopoverTrigger render=render>{children()}</PopoverTrigger> }.into_any(),
        Some(hint) => view! {
            <Tooltip>
                <PopoverTrigger render=tooltip_area(render, TooltipArea::hover())>{children()}</PopoverTrigger>
                <TooltipContent side=tips.side class=hint_class(board)>
                    {move || hint.get()}
                </TooltipContent>
            </Tooltip>
        }
        .into_any(),
    };
    view! {
        <Popover open=open on_open_change=move |next: bool| open.set(next)>
            {trigger}
            <PopoverContent class=content align=Align::Start>
                <Calendar
                    selected=CalendarSelection::day_or_range(is_range, day, shown)
                    on_day_click=choose
                    default_month=day.get_untracked()
                    locale=rules.locale
                    week_starts_on=rules.week_start
                />
            </PopoverContent>
        </Popover>
    }
}

/// Emplacement pour les boutons de l'application, à côté de la navigation.
#[component]
pub fn EventCalendarToolbar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    view! {
        <div
            data-slot="event-calendar-toolbar"
            class=move || {
                cn!(
                    "flex items-center gap-2",
                    board.class(|classes| classes.toolbar),
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Barre de navigation. Sans enfants, elle contient aujourd'hui, les vues, les flèches et le titre.
#[component]
pub fn EventCalendarNav(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// À couper quand le calendrier n'a qu'une vue.
    #[prop(default = true)]
    view_switcher: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let EventCalendarNavTooltips { delay, close_delay, timeout, .. } = board.look.nav_tooltips.get_untracked();
    let children = children.unwrap_or_else(|| {
        Box::new(move || {
            view! {
                <TooltipProvider delay=delay close_delay=close_delay timeout=timeout>
                    <EventCalendarNavToday />
                    {view_switcher.then(|| view! { <EventCalendarViewSwitcher /> })}
                    <div class="flex items-center">
                        <EventCalendarNavPrevious />
                        <EventCalendarNavNext />
                    </div>
                    <EventCalendarTitle class="ms-3" />
                    <div class="grow"></div>
                </TooltipProvider>
            }
            .into_any()
        })
    });
    view! {
        <div
            data-slot="event-calendar-nav"
            class=move || {
                cn!(
                    "flex min-w-0 flex-wrap items-center gap-1 px-2 py-2",
                    if board.look.sticky_nav.get() { "bg-background sticky top-0 z-30" } else { "" },
                    board.class(|classes| classes.nav),
                    class.get().unwrap_or_default()
                )
            }
        >
            {children()}
        </div>
    }
}
