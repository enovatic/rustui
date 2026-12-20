use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar24() -> impl IntoView {
    let date = RwSignal::new(None::<Date>);
    view! {
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-24-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class=move || {
                        if date.get().is_none() { "truncate text-muted-foreground" } else { "truncate" }
                    }>{move || date.get().map_or("Pick a date".to_string(), |date| date.format("PPP"))}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="opacity-60 transition-opacity group-hover/pick-date:opacity-100"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-0">
                <Calendar selected=date />
            </PopoverContent>
        </Popover>
    }
}
