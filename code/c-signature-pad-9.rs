use leptos::prelude::*;
use rustui::*;

const PEN: &str = "c-signature-pad-9-pen";

fn input_label(kind: SignaturePadPointerType) -> &'static str {
    match kind {
        SignaturePadPointerType::Pen => "Stylus, width from pressure",
        SignaturePadPointerType::Touch => "Finger, width from speed",
        SignaturePadPointerType::Mouse => "Mouse, width from speed",
    }
}

#[component]
pub fn CSignaturePad9() -> impl IntoView {
    let pen_only = RwSignal::new(false);
    let last_input = RwSignal::new(None::<SignaturePadPointerType>);
    view! {
        // A stylus reports pressure; accepting only it ignores a resting palm.
        <SignaturePad
            pointer_types=Signal::derive(move || pen_only.get().then(|| vec![SignaturePadPointerType::Pen]))
            on_stroke_start=move |kind| last_input.set(Some(kind))
            class="mx-auto max-w-lg"
        >
            <Field orientation=FieldOrientation::Horizontal>
                <FieldContent>
                    <FieldLabel html_for=PEN>"Pen only"</FieldLabel>
                    <FieldDescription>
                        "Ignore touch and mouse, so a hand resting on the screen leaves no marks."
                    </FieldDescription>
                </FieldContent>
                <Switch id=PEN checked=pen_only on_checked_change=move |checked| pen_only.set(checked) />
            </Field>
            <SignaturePadArea class="h-48">
                <SignaturePadGuide />
                <SignaturePadPlaceholder>
                    {move || {
                        if pen_only.get() { "Sign with a stylus" } else { "Sign with a stylus, finger or mouse" }
                    }}
                </SignaturePadPlaceholder>
                <SignaturePadControls position=SignaturePadControlsPosition::TopEnd>
                    <SignaturePadClear variant=ButtonVariant::Ghost />
                </SignaturePadControls>
            </SignaturePadArea>
            <div class="text-muted-foreground flex items-center gap-2 text-xs">
                "Last stroke"
                <Badge variant=BadgeVariant::Outline>
                    {move || last_input.get().map_or("None yet", input_label)}
                </Badge>
            </div>
        </SignaturePad>
    }
}
