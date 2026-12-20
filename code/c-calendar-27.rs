use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Time slots, and whether they are still available.
const SLOTS: [(&str, bool); 18] = [
    ("09:00", false),
    ("09:30", false),
    ("10:00", true),
    ("10:30", true),
    ("11:00", true),
    ("11:30", true),
    ("12:00", false),
    ("12:30", true),
    ("13:00", true),
    ("13:30", true),
    ("14:00", true),
    ("14:30", false),
    ("15:00", false),
    ("15:30", true),
    ("16:00", true),
    ("16:30", true),
    ("17:00", true),
    ("17:30", true),
];

#[component]
pub fn CCalendar27() -> impl IntoView {
    let today = Date::today();
    let date = RwSignal::new(today);
    let time = RwSignal::new(None::<&str>);
    let selected = CalendarSelection::single(Signal::derive(move || Some(date.get())), move |new| {
        if let Some(new) = new {
            date.set(new);
            time.set(None);
        }
    });
    let slot = move |(slot, is_available): (&'static str, bool)| {
        view! {
            <Button
                class="w-full"
                disabled=!is_available
                on:click=move |_| time.set(Some(slot))
                size=ButtonSize::Sm
                variant=Signal::derive(move || {
                    if time.get() == Some(slot) { ButtonVariant::Default } else { ButtonVariant::Outline }
                })
            >
                {slot}
            </Button>
        }
    };
    view! {
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-27-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class="truncate text-muted-foreground">{move || date.get().format("LLL dd, y")}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="text-muted-foreground/80 group-hover:text-foreground shrink-0 transition-colors"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-0">
                <Card class="p-0">
                    <CardContent class="p-0">
                        <div class="flex max-sm:flex-col">
                            <Calendar selected=selected disabled=vec![DateMatcher::Before(today)] />
                            <div class="relative w-full max-sm:h-48 sm:w-40">
                                <div class="absolute inset-0 py-4 max-sm:border-t">
                                    <ScrollArea class="h-full sm:border-s">
                                        <div class="space-y-3">
                                            <div class="flex h-5 shrink-0 items-center px-5">
                                                <p class="text-sm font-medium">{move || date.get().format("EEEE, d")}</p>
                                            </div>
                                            <div class="grid gap-1.5 px-5 max-sm:grid-cols-2">
                                                {SLOTS.map(slot).collect_view()}
                                            </div>
                                        </div>
                                    </ScrollArea>
                                </div>
                            </div>
                        </div>
                    </CardContent>
                </Card>
            </PopoverContent>
        </Popover>
    }
}
