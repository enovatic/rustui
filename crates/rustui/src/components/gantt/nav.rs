//! Barre du haut : aujourd'hui, échelle, période précédente et suivante, titre.

use super::model::GanttScale;
use super::store::Board;
use crate::components::tooltip::{TooltipArea, tooltip_area};
use crate::components::{
    ButtonSize, Calendar, CalendarSelection, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuTrigger, Popover, PopoverContent, PopoverTrigger, Tooltip, TooltipContent,
    TooltipProvider, TooltipTrigger, button_variants,
};
use crate::icons::{Icon, lucide};
use crate::overlay::Side;
use crate::overlay::parts::{Text, own_class};
use crate::{As, cn};
use leptos::prelude::*;

/// Bouton de la barre, à l'apparence choisie sur le Gantt.
fn nav_button(board: Board, slot: &'static str, icon: bool) -> As {
    let look = board.look;
    let class = move || {
        let size = match (look.nav_size.get(), icon) {
            (ButtonSize::Sm, true) => ButtonSize::IconSm,
            (_, true) => ButtonSize::Icon,
            (size, false) => size,
        };
        button_variants(Some(look.nav_variant.get()), Some(size))
    };
    As::button().base(Signal::derive(class)).slot(slot).attr("type", "button").attr("tabindex", "0")
}

/// Bouton et son infobulle. `hint` vide : pas d'infobulle.
fn hinted(render: As, hint: Option<Signal<String>>, children: Children) -> AnyView {
    let Some(hint) = hint else { return render.view(Some(children)) };
    view! {
        <Tooltip>
            <TooltipTrigger render=render>{children()}</TooltipTrigger>
            <TooltipContent side=Side::Bottom>{move || hint.get()}</TooltipContent>
        </Tooltip>
    }
    .into_any()
}

/// Revient à aujourd'hui. Son infobulle donne la date du jour.
#[component]
pub fn GanttNavToday(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte de l'infobulle, à la place de la date du jour.
    #[prop(into, optional)]
    tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let labels = board.rules.labels;
    let render = nav_button(board, "gantt-nav-today", false)
        .class(own_class(class))
        .attrs([("data-active", truthy(move || board.range.get().1.contains(board.now.get())))])
        .on_click(move || board.go_to(board.clock()));
    let today = Signal::derive(move || board.today.get().format_in(labels.get().day_title, board.rules.locale.get()));
    let children = children.unwrap_or_else(|| Box::new(move || (move || labels.get().today).into_any()));
    hinted(render, (!no_tooltip).then(|| tooltip.unwrap_or(today)), children)
}

/// Attribut à `true`, ou absent.
pub(super) fn truthy(on: impl Fn() -> bool + Send + Sync + 'static) -> Text {
    Signal::derive(move || on().then(|| "true".to_string()))
}

/// Période précédente.
#[component]
pub fn GanttNavPrevious(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    arrow(-1, "gantt-nav-prev", class, tooltip, no_tooltip, children)
}

/// Période suivante.
#[component]
pub fn GanttNavNext(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    arrow(1, "gantt-nav-next", class, tooltip, no_tooltip, children)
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
    hinted(render, (!no_tooltip).then(|| tooltip.unwrap_or(name)), children)
}

/// Titre de la période que l'on regarde. Il suit le défilement.
#[component]
pub fn GanttTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Met en forme le titre, reçu en texte.
    #[prop(into, optional)]
    format: Option<Callback<String, String>>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let title = Memo::new(move |_| board.title());
    view! {
        <div
            data-slot="gantt-title"
            aria-live="polite"
            class=move || cn!("min-w-0 truncate text-sm font-semibold", class.get().unwrap_or_default())
        >
            {move || match format {
                Some(format) => format.run(title.get()),
                None => title.get(),
            }}
        </div>
    }
}

/// Menu des échelles, du jour à l'année.
#[component]
pub fn GanttScaleSwitcher(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] tooltip: Option<Signal<String>>,
    #[prop(optional)] no_tooltip: bool,
    /// Échelles proposées, dans l'ordre du menu. Par défaut, toutes.
    #[prop(into, default = GanttScale::ALL.to_vec())]
    scales: Vec<GanttScale>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let board = expect_context::<Board>();
    let labels = board.rules.labels;
    let select_view = Signal::derive(move || labels.get().select_view.to_string());
    let hint = tooltip.unwrap_or(select_view);
    let (open, tip) = (RwSignal::new(false), RwSignal::new(false));
    let scales = StoredValue::new(scales);
    let children = children.unwrap_or_else(|| {
        Box::new(move || {
            view! {
                {move || labels.get().scales[board.scale.get() as usize]}
                <Icon icon=lucide::CHEVRON_DOWN_ICON class="size-4 opacity-60" />
            }
            .into_any()
        })
    });
    let trigger = move || {
        let render = nav_button(board, "gantt-scale-switcher", false)
            .class(Signal::derive(move || cn!("gap-1", class.get().unwrap_or_default())))
            .attr("aria-label", select_view);
        view! { <DropdownMenuTrigger render=tooltip_area(render, TooltipArea::hover())>{children()}</DropdownMenuTrigger> }
    };
    let choices = move || {
        let choice = |scale: GanttScale| {
            view! {
                <DropdownMenuItem
                    attr:data-active=move || (board.scale.get() == scale).then_some("true")
                    on:click=move |_| {
                        open.set(false);
                        board.set_scale(scale);
                    }
                >
                    {move || labels.get().scales[scale as usize]}
                </DropdownMenuItem>
            }
        };
        scales.get_value().into_iter().map(choice).collect_view()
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
                {(!no_tooltip)
                    .then(|| view! { <TooltipContent side=Side::Bottom>{move || hint.get()}</TooltipContent> })}
            </Tooltip>
            <DropdownMenuContent class="min-w-36">
                <DropdownMenuGroup>
                    <DropdownMenuLabel class="text-muted-foreground font-normal">
                        {move || labels.get().select_view}
                    </DropdownMenuLabel>
                    {choices()}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// Bouton qui ouvre un calendrier pour aller à une date.
#[component]
pub fn GanttDatePicker(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let board = expect_context::<Board>();
    let rules = board.rules;
    let open = RwSignal::new(false);
    let day = Signal::derive(move || Some(rules.zone.get().date(board.date.get())));
    let render = nav_button(board, "gantt-date-picker", true)
        .class(own_class(class))
        .attr("aria-label", Signal::derive(move || rules.labels.get().go_to_date.to_string()));
    let choose = move |date: Option<crate::Date>| {
        if let Some(date) = date {
            board.go_to(rules.zone.get_untracked().midnight(date));
            open.set(false);
        }
    };
    view! {
        <Popover open=open on_open_change=move |next: bool| open.set(next)>
            <PopoverTrigger render=render>
                <Icon icon=lucide::CALENDAR_ICON class="size-4" />
            </PopoverTrigger>
            <PopoverContent class="w-auto p-0!" align=crate::Align::Start>
                <Calendar
                    selected=CalendarSelection::single(day, choose)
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
pub fn GanttToolbar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="gantt-toolbar"
            class=move || cn!("flex items-center gap-2", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Barre de navigation. Sans enfants, elle contient aujourd'hui, l'échelle, les flèches et le titre.
#[component]
pub fn GanttNav(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let sticky = expect_context::<Board>().look.sticky_nav;
    let children = children.unwrap_or_else(|| {
        Box::new(|| {
            view! {
                <TooltipProvider delay=600.0 close_delay=0.0 timeout=300.0>
                    <GanttNavToday />
                    <GanttScaleSwitcher />
                    <div class="flex items-center">
                        <GanttNavPrevious />
                        <GanttNavNext />
                    </div>
                    <GanttTitle />
                    <div class="grow"></div>
                </TooltipProvider>
            }
            .into_any()
        })
    });
    view! {
        <div
            data-slot="gantt-nav"
            class=move || {
                cn!(
                    "flex min-w-0 flex-wrap items-center gap-2 border-b px-3 py-2",
                    if sticky.get() { "bg-background sticky top-0 z-30" } else { "" },
                    class.get().unwrap_or_default()
                )
            }
        >
            {children()}
        </div>
    }
}
