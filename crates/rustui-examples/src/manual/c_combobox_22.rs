use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    None,
    Low,
    Medium,
    High,
    Urgent,
}

const PRIORITIES: [(&str, &str, Tone); 5] = [
    ("none", "No Priority", Tone::None),
    ("low", "Low", Tone::Low),
    ("medium", "Medium", Tone::Medium),
    ("high", "High", Tone::High),
    ("urgent", "Urgent", Tone::Urgent),
];

#[component]
pub fn CCombobox22() -> impl IntoView {
    let priority = RwSignal::new(PRIORITIES[0].0.to_string());
    let chosen = |value: Values| match PRIORITIES.iter().find(|(id, ..)| *id == value.first()) {
        Some((_, label, tone)) => priority_label(label, *tone).into_any(),
        None => view! { <span class="text-muted-foreground">"Set priority"</span> }.into_any(),
    };
    let option = |(value, label, tone): (&'static str, &'static str, Tone)| {
        view! { <ComboboxItem value=value>{priority_label(label, tone)}</ComboboxItem> }
    };
    view! {
        <Field class="max-w-xs">
            <Combobox
                items=PRIORITIES.map(|(value, label, _)| (value, label))
                value=priority
                on_value_change=move |next| priority.set(next)
                auto_highlight=true
            >
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=chosen />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Change priority" class="mb-1" />
                    <ComboboxEmpty>"No priorities found."</ComboboxEmpty>
                    <ComboboxList>
                        {PRIORITIES.map(option).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

fn priority_label(label: &'static str, tone: Tone) -> impl IntoView {
    let urgent = tone == Tone::Urgent;
    let color = if urgent { "text-yellow-500!" } else { "text-foreground!" };
    view! {
        <span class=cn!("text-foreground! flex min-w-0 items-center gap-2", if urgent { "text-yellow-500!" } else { "" })>
            {priority_glyph(tone)}
            <span class=cn!("truncate", color)>{label}</span>
        </span>
    }
}

fn priority_glyph(tone: Tone) -> AnyView {
    let bars = match tone {
        Tone::None => {
            let class = "text-muted-foreground! [&_*]:text-muted-foreground! size-4 shrink-0";
            return view! { <Icon icon=lucide::MORE_HORIZONTAL_ICON class=class /> }.into_any();
        }
        Tone::Urgent => {
            let class = "size-4 shrink-0 text-yellow-500! [&_*]:text-yellow-500!";
            return view! { <Icon icon=lucide::TRIANGLE_ALERT_ICON class=class /> }.into_any();
        }
        Tone::Low => 1,
        Tone::Medium => 2,
        Tone::High => 3,
    };
    // Bars above the level stay visible, but faded.
    let bar = |(index, (x, y, height))| {
        view! {
            <rect x=x y=y width="2.5" height=height rx="1" fill="currentColor" opacity=(index >= bars).then_some("0.28") />
        }
    };
    view! {
        <svg
            aria-hidden="true"
            viewBox="0 0 16 16"
            fill="none"
            class=cn!("size-4 shrink-0", "text-foreground! [&_*]:text-foreground!")
        >
            {[("3", "9", "4"), ("7", "6", "7"), ("11", "3", "10")].into_iter().enumerate().map(bar).collect_view()}
        </svg>
    }
    .into_any()
}
