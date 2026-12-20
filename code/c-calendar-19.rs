use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar19() -> impl IntoView {
    let today = Date::today();
    let date = RwSignal::new(Some(today));
    let time = RwSignal::new("10:00".to_string());
    let booked = DateRange::new(today, today.add_days(2));
    let slot = move |index: u32| {
        let label = format!("{:02}:{:02}", 9 + index / 4, index % 4 * 15);
        let own = label.clone();
        let chosen = label.clone();
        view! {
            <Button
                variant=Signal::derive(move || {
                    if time.with(|time| *time == own) { ButtonVariant::Default } else { ButtonVariant::Outline }
                })
                on:click=move |_| time.set(chosen.clone())
                class="w-full shadow-none"
            >
                {label}
            </Button>
        }
    };
    let summary = move |date: Date| {
        view! {
            <Icon icon=lucide::CIRCLE_CHECK_ICON class="size-4 shrink-0" />
            <span class="text-sm">
                "Your meeting is booked for"
                {" "}
                <span class="font-medium">{" "} {date.format("EEEE, MMMM d")} {" "}</span>
                "at "
                <span class="font-medium">{time}</span>
            </span>
        }
    };
    view! {
        <Card class="gap-0 p-0">
            <CardHeader class="flex h-max items-center justify-start border-b px-4! py-3!">
                <CardTitle>"Book your appointment"</CardTitle>
            </CardHeader>
            <CardContent class="relative p-0 md:pr-48">
                <div class="p-4">
                    <Calendar selected=date disabled=vec![booked.into()] show_outside_days=false />
                </div>
                <div class="inset-y-0 right-0 flex w-full flex-col gap-4 border-t max-md:h-60 md:absolute md:w-48 md:border-t-0 md:border-l">
                    <ScrollArea class="h-full">
                        <div class="flex flex-col gap-2 p-4">{(0..37).map(slot).collect_view()}</div>
                    </ScrollArea>
                </div>
            </CardContent>
            <CardFooter class="flex flex-col gap-4 border-t px-4 py-3! md:flex-row">
                <div class="flex max-w-64 items-center gap-2 text-sm">
                    {move || match date.get() {
                        Some(date) => summary(date).into_any(),
                        None => "Select a date and time for your meeting.".into_any(),
                    }}
                </div>
                <Button
                    disabled=Signal::derive(move || date.get().is_none())
                    class="w-full md:ml-auto md:w-auto"
                    variant=ButtonVariant::Outline
                >
                    "Confirm"
                </Button>
            </CardFooter>
        </Card>
    }
}
