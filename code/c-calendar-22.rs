use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Hours and minutes.
type Time = (u32, u32);

const YEAR: i32 = 2026;
const EVENTS: [(&str, &str, Time, Time, &str); 3] = [
    ("Product Launch", "Jan 24", (10, 0), (11, 30), "after:bg-green-500"),
    ("Weekly Standup", "Jan 28", (13, 0), (13, 30), "after:bg-yellow-500"),
    ("Code Review Session", "Jan 31", (15, 0), (16, 0), "after:bg-blue-500"),
];

/// "1:30pm", or "13:30" where people use a 24-hour clock.
fn clock((hour, minute): Time, is_24_hour: bool) -> String {
    if is_24_hour {
        return format!("{hour}:{minute:02}");
    }
    let (half, hour) = (if hour < 12 { "am" } else { "pm" }, if hour % 12 == 0 { 12 } else { hour % 12 });
    if minute == 0 { format!("{hour}{half}") } else { format!("{hour}:{minute:02}{half}") }
}

#[component]
pub fn CCalendar22() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    let is_24_hour = RwSignal::new(false);
    Effect::new(move || {
        let language = window().navigator().language().unwrap_or_default();
        let now = js_sys::Date::new_0().to_locale_time_string(&language);
        is_24_hour.set(!String::from(now).contains('M'));
    });
    let event = move |(title, day, from, to, color): (&'static str, &'static str, Time, Time, &'static str)| {
        let time = move || {
            let year = if Date::today().year() == YEAR { String::new() } else { format!(", {YEAR}") };
            format!("{day}, {} - {}{year}", clock(from, is_24_hour.get()), clock(to, is_24_hour.get()))
        };
        view! {
            <div class=format!(
                "bg-muted relative p-2 pl-6 text-sm after:absolute after:inset-y-2 after:left-2 after:w-1 rounded-md after:rounded-full {color}",
            )>
                <div class="font-medium">{title}</div>
                <div class="text-muted-foreground text-xs">{time}</div>
            </div>
        }
    };
    view! {
        <Card class="w-2xs py-4">
            <CardContent class="px-4">
                <Calendar selected=date class="w-full bg-transparent p-0" required=true />
            </CardContent>
            <CardFooter class="flex flex-col items-start gap-3 border-t px-4! pt-3! pb-0!">
                <div class="flex w-full items-center justify-between px-1">
                    <div class="text-sm font-medium">
                        {move || date.get().map(|date| date.format("MMMM d, yyyy"))}
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        class="size-6"
                        attr:title="Add Event"
                    >
                        <Icon icon=lucide::PLUS_ICON />
                        <span class="sr-only">"Add Event"</span>
                    </Button>
                </div>
                <div class="flex w-full flex-col gap-2">{EVENTS.map(event).collect_view()}</div>
            </CardFooter>
        </Card>
    }
}
