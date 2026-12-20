use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar30() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today().start_of_month().add_days(11)));
    let time = |id: &'static str, label: &'static str, value: &'static str| {
        view! {
            <Field class="gap-1.5">
                <FieldLabel html_for=id>{label}</FieldLabel>
                <InputGroup>
                    <InputGroupInput
                        attr:id=id
                        r#type="time"
                        attr:step="1"
                        attr:value=value
                        class="appearance-none [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none"
                    />
                    <InputGroupAddon>
                        <Icon icon=lucide::CLOCK_ICON />
                    </InputGroupAddon>
                </InputGroup>
            </Field>
        }
    };
    view! {
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-30-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class=move || {
                        if date.get().is_some() { "truncate text-muted-foreground" } else { "truncate" }
                    }>{move || date.get().map_or("Pick a date and time".to_string(), |date| date.format("PPP"))}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="text-muted-foreground/80 group-hover:text-foreground shrink-0 transition-colors"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto">
                <Calendar selected=date class="p-0" />
                <Separator />
                <FieldGroup class="grid grid-cols-2 gap-2.5">
                    {time("time-from", "Start Time", "10:30:00")} {time("time-to", "End Time", "12:30:00")}
                </FieldGroup>
            </PopoverContent>
        </Popover>
    }
}
