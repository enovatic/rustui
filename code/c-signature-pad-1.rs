use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSignaturePad1() -> impl IntoView {
    let saved = RwSignal::new(Vec::<SignaturePadStroke>::new());
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-3">
            <SignaturePad>
                <SignaturePadArea variant=SignaturePadAreaVariant::Muted class="h-60">
                    <SignaturePadPlaceholder />
                    <SignaturePadControls position=SignaturePadControlsPosition::BottomEnd>
                        <SignaturePadClear />
                        <SignaturePadSave
                            format=SignaturePadFormat::Json
                            on_save=move |(_, strokes)| saved.set(strokes)
                        />
                    </SignaturePadControls>
                </SignaturePadArea>
            </SignaturePad>
            <div role="status">
                <Show when=move || !saved.read().is_empty()>
                    <div class="text-muted-foreground flex items-center gap-3 text-sm">
                        "Saved" <SignaturePadPreview strokes=saved class="h-8 w-auto" />
                    </div>
                </Show>
            </div>
        </div>
    }
}
