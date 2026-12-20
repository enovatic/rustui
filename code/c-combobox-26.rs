use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Choosing it clears the selection.
const NO_LABEL: &str = "no-label";

const LABELS: [(&str, &str, &str); 4] = [
    ("feature", "Feature", "bg-sky-500"),
    ("bug", "Bug", "bg-rose-500"),
    ("improvement", "Improvement", "bg-emerald-500"),
    ("design", "Design", "bg-violet-500"),
];

#[component]
pub fn CCombobox26() -> impl IntoView {
    let labels = RwSignal::new(LABELS.map(|(id, ..)| id.to_string()).to_vec());
    let choose = move |next: Vec<String>| {
        labels.set(if next.iter().any(|id| id == NO_LABEL) { Vec::new() } else { next });
    };
    let items: Vec<_> = [(NO_LABEL, "No label")].into_iter().chain(LABELS.map(|(id, label, _)| (id, label))).collect();
    let option = |(id, label, color): (&'static str, &'static str, &'static str)| {
        view! { <ComboboxItem value=id>{label_row(label, color)}</ComboboxItem> }
    };
    view! {
        <Field class="max-w-xs">
            <Combobox
                multiple=true
                items=items
                values=labels
                on_values_change=choose
                auto_highlight=true
            >
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=summary />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select labels" class="mb-1" />
                    <ComboboxEmpty>"No labels found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value=NO_LABEL>
                            <span class="truncate">"No label"</span>
                        </ComboboxItem>
                        <ComboboxSeparator />
                        {LABELS.map(option).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

fn summary(selected: Values) -> AnyView {
    const VISIBLE: usize = 3;
    let selected: Vec<_> = selected.0.iter().filter_map(|id| LABELS.iter().find(|(other, ..)| other == id)).collect();
    match selected.as_slice() {
        [] => view! {
            <span class="flex min-w-0 items-center gap-2">
                <Icon icon=lucide::TAG_ICON class="size-4 shrink-0 text-muted-foreground" />
                <span class="text-muted-foreground truncate">"Add label"</span>
            </span>
        }
        .into_any(),
        [(_, label, color)] => label_row(label, color).into_any(),
        several => {
            let names: Vec<_> = several.iter().map(|(_, label, _)| *label).collect();
            let hidden = several.len().saturating_sub(VISIBLE);
            view! {
                <span class="flex min-w-0 items-center gap-1">
                    <span class="sr-only">"Selected labels: " {names.join(", ")}</span>
                    {several.iter().take(VISIBLE).map(|(.., color)| dot(color)).collect_view()}
                    {(hidden > 0).then(|| view! {
                        <span class="text-muted-foreground ml-0.5 text-xs tabular-nums">"+" {hidden}</span>
                    })}
                </span>
            }
            .into_any()
        }
    }
}

fn label_row(label: &'static str, color: &'static str) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            {dot(color)}
            <span class="truncate">{label}</span>
        </span>
    }
}

fn dot(color: &'static str) -> impl IntoView {
    view! { <span aria-hidden="true" class=cn!("size-3 shrink-0 rounded-full", color)></span> }
}
