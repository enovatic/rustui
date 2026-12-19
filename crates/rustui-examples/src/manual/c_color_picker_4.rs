use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CColorPicker4() -> impl IntoView {
    let overlay = RwSignal::new(Some("rgb(15 23 42 / 0.55)".to_string()));
    view! {
        <Card class="w-full max-w-sm overflow-hidden pt-0">
            <div class="relative flex h-40 items-end bg-[linear-gradient(135deg,#f97316,#ec4899_45%,#6366f1)] p-5">
                <div
                    aria-hidden="true"
                    class="absolute inset-0"
                    style:background=move || overlay.get().unwrap_or_else(|| "transparent".into())
                />
                <div class="relative">
                    <p class="text-xs font-medium tracking-wide text-white/80 uppercase">"New season"</p>
                    <p class="text-lg font-semibold text-white">"Spring collection"</p>
                </div>
            </div>
            <CardContent>
                <Field>
                    <FieldLabel attr:id="banner-overlay-label" html_for="banner-overlay">
                        "Banner overlay"
                    </FieldLabel>
                    // `alpha` adds the opacity slider and field; the RGB format writes the value as rgb(15 23 42 / 0.55),
                    // ready for a style attribute.
                    <ColorPicker
                        id="banner-overlay"
                        value=overlay
                        on_value_change=move |next| overlay.set(next)
                        alpha=true
                        format=ColorPickerFormat::Rgb
                        labelled_by="banner-overlay-label"
                        described_by="banner-overlay-description"
                    />
                    <FieldDescription attr:id="banner-overlay-description">
                        "Darken the artwork so the headline stays readable."
                    </FieldDescription>
                </Field>
            </CardContent>
        </Card>
    }
}
