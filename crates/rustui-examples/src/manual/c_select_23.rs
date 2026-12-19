use leptos::prelude::*;
use rustui::*;

const STATUSES: [(&str, &str, &str); 6] = [
    ("ready", "Ready", "bg-emerald-400"),
    ("error", "Error", "bg-red-500"),
    ("building", "Building", "bg-amber-500"),
    ("queued", "Queued", "bg-blue-500"),
    ("initializing", "Initializing", "bg-primary"),
    ("canceled", "Canceled", "bg-fuchsia-500"),
];

#[component]
pub fn CSelect23() -> impl IntoView {
    let selected = RwSignal::new(STATUSES[..5].iter().map(|(value, ..)| value.to_string()).collect::<Vec<_>>());
    let summary = |values: Values| {
        let shown = STATUSES.iter().filter(|(value, ..)| values.0.iter().any(|v| v == value));
        let dots = shown.map(|(.., color)| view! { <div class=cn!("ring-background size-2.5 shrink-0 rounded-full ring-2", *color)></div> });
        view! {
            <div class="flex items-center gap-2 overflow-hidden">
                <div class="flex -space-x-1 overflow-hidden">{dots.collect_view()}</div>
                <span class="truncate">"Status"</span>
                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                    {values.0.len()} "/" {STATUSES.len()}
                </Badge>
            </div>
        }
    };
    let option = |(value, label, color): (&'static str, &'static str, &'static str)| {
        view! {
            <SelectItem value=value>
                <div class="flex items-center gap-2">
                    <div class=cn!("size-2 rounded-full", color)></div>
                    <span>{label}</span>
                </div>
            </SelectItem>
        }
    };
    view! {
        <Field class="max-w-xs">
            <Select
                multiple=true
                values=selected
                on_values_change=move |next| selected.set(next)
                items=STATUSES.map(|(value, label, _)| (value, label))
            >
                <SelectTrigger class="w-full justify-between">
                    <SelectValue view=summary />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false class="min-w-48">
                    <SelectGroup>{STATUSES.map(option).collect_view()}</SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
