use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDateSelector1() -> impl IntoView {
    let value = RwSignal::new(None::<DateSelectorValue>);
    view! {
        <div class="flex w-full flex-col items-center gap-5">
            <Card class="p-0">
                <CardContent class="p-3">
                    <DateSelector
                        value=value
                        on_change=move |next| value.set(Some(next))
                        label="Due date"
                        input_hint="Try: 2025, Q4, 05/10/2025"
                    />
                </CardContent>
            </Card>
            {move || match value.get() {
                Some(value) => {
                    view! {
                        <pre class="bg-muted w-full overflow-auto rounded-md p-3 font-mono text-xs md:w-[500px]">
                            {to_json(&value)}
                        </pre>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <div class="text-muted-foreground text-sm">
                            "No value selected. Select a date to see the debug information."
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// Only the fields that are set, one per line.
fn to_json(value: &DateSelectorValue) -> String {
    let date = |date: Date| format!("\"{}\"", date.format("MM/dd/yyyy"));
    let bound =
        |bound: DateSelectorBound| format!("{{\n    \"year\": {},\n    \"value\": {}\n  }}", bound.year, bound.value);
    let fields = [
        ("period", Some(format!("\"{}\"", value.period.as_str()))),
        ("operator", Some(format!("\"{}\"", value.operator.as_str()))),
        ("startDate", value.start_date.map(date)),
        ("endDate", value.end_date.map(date)),
        ("year", value.year.map(|year| year.to_string())),
        ("month", value.month.map(|month| month.to_string())),
        ("quarter", value.quarter.map(|quarter| quarter.to_string())),
        ("halfYear", value.half_year.map(|half| half.to_string())),
        ("rangeStart", value.range_start.map(bound)),
        ("rangeEnd", value.range_end.map(bound)),
    ];
    let lines: Vec<_> =
        fields.into_iter().filter_map(|(name, value)| Some(format!("  \"{name}\": {}", value?))).collect();
    format!("{{\n{}\n}}", lines.join(",\n"))
}
