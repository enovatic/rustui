use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar26() -> impl IntoView {
    let today = Date::today();
    let month = RwSignal::new(today);
    let date = RwSignal::new(Some(today));
    let is_year_view = RwSignal::new(false);
    let classes = CalendarClasses {
        month_caption: Some("justify-start"),
        nav: Some(
            "flex items-center w-full absolute inset-x-0 justify-end pointer-events-none [&>button]:pointer-events-auto",
        ),
        ..Default::default()
    };
    let caption = move |text: Signal<String>| {
        view! {
            <Button
                class="data-[state=open]:text-muted-foreground/80 -ms-2 flex items-center gap-2 text-sm font-medium hover:bg-transparent [&[data-state=open]>svg]:rotate-180"
                attr:data-state=move || if is_year_view.get() { "open" } else { "closed" }
                on:click=move |_| is_year_view.update(|open| *open = !*open)
                size=ButtonSize::Sm
                variant=ButtonVariant::Ghost
            >
                {text}
                <Icon
                    icon=lucide::CHEVRON_DOWN_ICON
                    class="text-muted-foreground/80 shrink-0 transition-transform duration-200"
                />
            </Button>
        }
        .into_any()
    };
    let grid = move |grid: CalendarGrid| {
        view! {
            <div class="relative">
                <table class=grid.class>{(grid.children)()}</table>
                {move || is_year_view.get().then(|| view! { <MonthPicker today=today month=month open=is_year_view /> })}
            </div>
        }
        .into_any()
    };
    view! {
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-26-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class=move || {
                        if date.get().is_some() { "truncate text-muted-foreground" } else { "truncate" }
                    }>{move || date.get().map_or("Pick a date".to_string(), |date| date.format("LLL dd, y"))}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="text-muted-foreground/80 group-hover:text-foreground shrink-0 transition-colors"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-0">
                <Card class="p-0">
                    <CardContent class="p-0">
                        <Calendar
                            selected=date
                            month=month
                            on_month_change=move |new| month.set(new)
                            start_month=today.add_years(-10).start_of_year()
                            end_month=today.add_years(10).end_of_year()
                            classes=classes
                            caption=caption
                            month_grid=grid
                        />
                    </CardContent>
                </Card>
            </PopoverContent>
        </Popover>
    }
}

/// Covers the days: pick a year, then one of its months.
#[component]
fn MonthPicker(today: Date, month: RwSignal<Date>, open: RwSignal<bool>) -> impl IntoView {
    let selected_year = RwSignal::new(None::<i32>);
    let area = NodeRef::<Div>::new();
    Effect::new(move || {
        selected_year.track();
        if let Some(area) = area.get()
            && let Ok(Some(active)) = area.query_selector("[data-active='true']")
        {
            let options = ScrollIntoViewOptions::new();
            options.set_block(ScrollLogicalPosition::Center);
            active.scroll_into_view_with_scroll_into_view_options(&options);
        }
    });
    let variant = |active: bool| if active { ButtonVariant::Default } else { ButtonVariant::Outline };
    let years = move || {
        (today.year() - 10..=today.year() + 10)
            .map(|year| {
                let is_current = year == month.get().year();
                view! {
                    <Button
                        variant=variant(is_current)
                        size=ButtonSize::Sm
                        class="h-8"
                        attr:data-active=is_current.to_string()
                        on:click=move |_| selected_year.set(Some(year))
                    >
                        {year}
                    </Button>
                }
            })
            .collect_view()
    };
    let months = move |year: i32| {
        (1..=12)
            .filter_map(|number| Date::new(year, number, 1))
            .map(|first| {
                let is_current = first.is_same_month(month.get());
                view! {
                    <Button
                        variant=variant(is_current)
                        size=ButtonSize::Sm
                        class="h-8"
                        attr:data-active=is_current.to_string()
                        on:click=move |_| {
                            month.set(first);
                            open.set(false);
                        }
                    >
                        {first.format("MMM")}
                    </Button>
                }
            })
            .collect_view()
    };
    view! {
        <div class="bg-background absolute inset-0 z-20 -m-2">
            <div class="h-full" node_ref=area>
                <ScrollArea class="h-full">
                    <div class="px-3 pt-1 pb-3">
                        {move || match selected_year.get() {
                            None => view! { <div class="grid grid-cols-4 gap-2">{years}</div> }.into_any(),
                            Some(year) => {
                                view! {
                                    <div class="flex flex-col gap-2">
                                        <div class="flex items-center gap-2">
                                            <Button
                                                variant=ButtonVariant::Ghost
                                                size=ButtonSize::Sm
                                                class="px-2"
                                                on:click=move |_| selected_year.set(None)
                                            >
                                                <Icon
                                                    icon=lucide::CHEVRON_DOWN_ICON
                                                    class="mr-1 size-4 rotate-90"
                                                />
                                                {year}
                                            </Button>
                                        </div>
                                        <div class="grid grid-cols-3 gap-2">{move || months(year)}</div>
                                    </div>
                                }
                                    .into_any()
                            }
                        }}
                    </div>
                </ScrollArea>
            </div>
        </div>
    }
}
