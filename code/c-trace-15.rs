use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

/// Ligne, champ et problème.
const ERRORS: [(u32, &str, &str); 3] =
    [(12, "email", "Missing"), (87, "phone", "Not a phone number"), (233, "email", "Invalid domain")];
const TOTAL: u32 = 2404;

/// Nombre avec une virgule aux milliers, pour des valeurs sous le million.
fn grouped(number: u32) -> String {
    match number {
        0..1000 => number.to_string(),
        _ => format!("{},{:03}", number / 1000, number % 1000),
    }
}

#[component]
pub fn CTrace15() -> impl IntoView {
    let imported = RwSignal::new(0);
    let is_done = Memo::new(move |_| imported.get() >= TOTAL);
    Effect::new(move |_| {
        let next = (imported.get() + 143).min(TOTAL);
        if !is_done.get()
            && let Ok(timer) = set_timeout_with_handle(move || imported.set(next), Duration::from_millis(120))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let row = |(row, field, problem): (u32, &'static str, &'static str)| {
        view! {
            <TableRow>
                <TableCell class="py-1.5">{row}</TableCell>
                <TableCell class="py-1.5">
                    <code class="text-xs">{field}</code>
                </TableCell>
                <TableCell class="py-1.5">{problem}</TableCell>
            </TableRow>
        }
    };
    let running = Signal::derive(move || (!is_done.get()).then_some(TraceLineStatus::Running));
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::FILE_SPREADSHEET_ICON />
                    </TraceIcon>
                    <TraceTitle>"Parsed contacts-october.csv"</TraceTitle>
                    <TraceDescription>"2,418 rows"</TraceDescription>
                </TraceLine>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::ARROW_LEFT_RIGHT_ICON />
                    </TraceIcon>
                    <TraceTitle>"Mapped 8 of 9 columns"</TraceTitle>
                    <TraceDescription>"1 ignored"</TraceDescription>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=TraceLineStatus::Error>
                            <TraceIcon>
                                <Icon icon=lucide::CIRCLE_ALERT_ICON />
                            </TraceIcon>
                            <TraceTitle>"Rejected 14 invalid rows"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <div class="flex flex-col gap-2">
                            <Card class="p-0">
                                <CardContent class="p-0">
                                    <Table>
                                        <TableHeader>
                                            <TableRow>
                                                <TableHead class="h-8 w-14">"Row"</TableHead>
                                                <TableHead class="h-8">"Field"</TableHead>
                                                <TableHead class="h-8">"Problem"</TableHead>
                                            </TableRow>
                                        </TableHeader>
                                        <TableBody>{ERRORS.map(row).collect_view()}</TableBody>
                                    </Table>
                                </CardContent>
                            </Card>
                            <Button
                                variant=ButtonVariant::Link
                                size=ButtonSize::Xs
                                render=As::a().attr("href", "#")
                                class="self-start"
                            >
                                "Download all 14 rows as CSV"
                            </Button>
                        </div>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceLine status=running>
                    <TraceIcon>
                        <Icon icon=lucide::USERS_ICON />
                    </TraceIcon>
                    <TraceTitle>
                        {move || if is_done.get() { "Imported" } else { "Importing" }} " " {grouped(TOTAL)} {" "} "contacts"
                    </TraceTitle>
                    // Seul le résultat est annoncé : chaque pas noierait un lecteur d'écran sous les nombres.
                    <TraceDescription attr:aria-hidden=move || (!is_done.get()).to_string()>
                        {move || match is_done.get() {
                            true => "in 2.1s".to_string(),
                            false => format!("{} of {}", grouped(imported.get()), grouped(TOTAL)),
                        }}
                    </TraceDescription>
                </TraceLine>
            </Trace>
            <p role="status" class="sr-only">
                {move || is_done.get().then(|| format!("Imported {TOTAL} contacts"))}
            </p>
        </div>
    }
}
