use leptos::prelude::*;
use rustui::*;

const SWATCHES: [&str; 8] = ["#ef4444", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899"];

#[component]
pub fn CColorPicker1() -> impl IntoView {
    let value = RwSignal::new(Some("#6366f1".to_string()));
    view! {
        <Card class="w-full max-w-96">
            <CardContent>
                // `alpha` adds the opacity slider and field; `swatches` adds the presets row under the default panel.
                <ColorPicker
                    value=value
                    on_value_change=move |next| value.set(next)
                    alpha=true
                    swatches=SWATCHES.map(ColorPickerPreset::from).to_vec()
                    label="Fill color"
                >
                    <ColorPickerPanel />
                </ColorPicker>
            </CardContent>
        </Card>
    }
}
