use leptos::prelude::*;
use rustui::*;

/// Reads the picker through its hook, so it needs no value of its own.
#[component]
fn FormatList() -> impl IntoView {
    let picker = use_color_picker();
    let row = move |format: ColorPickerFormat| {
        let label = format.as_str().to_uppercase();
        let text = move || picker.color().map_or_else(|| "None".to_string(), |color| format_color(&color, format));
        view! {
            <li class="flex items-center gap-3 py-2 first:pt-0 last:pb-0">
                <span class="text-muted-foreground w-12 shrink-0 text-xs font-medium">{label.clone()}</span>
                <code class="min-w-0 flex-1 truncate font-mono text-sm">{text}</code>
                <ColorPickerCopy format=format size=ButtonSize::IconXs label=format!("Copy {label}") />
            </li>
        }
    };
    view! { <ul class="divide-y">{ColorPickerFormat::ALL.iter().copied().map(row).collect_view()}</ul> }
}

#[component]
pub fn CColorPicker7() -> impl IntoView {
    let value = RwSignal::new(Some("#14b8a6".to_string()));
    view! {
        <Card class="w-full">
            <CardContent>
                <ColorPicker value=value on_value_change=move |next| value.set(next) alpha=true label="Color to convert">
                    // Side by side once the card itself has room for the longest value (a container query, not the
                    // viewport); minmax(0, 1fr) columns truncate a value rather than push the copy buttons out.
                    <div class="@container">
                        <div class="grid grid-cols-1 gap-6 @xl:grid-cols-[13rem_minmax(0,1fr)] @xl:items-center">
                            <div class="flex flex-col gap-3">
                                <ColorPickerArea class="h-36" />
                                <ColorPickerSlider channel=ColorPickerChannel::Hue />
                                <ColorPickerSlider channel=ColorPickerChannel::Alpha />
                            </div>
                            <FormatList />
                        </div>
                    </div>
                </ColorPicker>
            </CardContent>
        </Card>
    }
}
