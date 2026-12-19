use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CSignaturePad2() -> impl IntoView {
    view! {
        <SignaturePad class="mx-auto max-w-lg">
            <div class="flex items-center gap-3">
                <ButtonGroup attr:aria-label="History">
                    <SignaturePadUndo />
                    <SignaturePadRedo />
                </ButtonGroup>
                <p class="text-muted-foreground hidden items-center gap-1.5 text-xs sm:flex">
                    <KbdGroup>
                        <Kbd>"Ctrl"</Kbd>
                        <Kbd>"Z"</Kbd>
                    </KbdGroup> "to undo"
                </p>
                <SignaturePadClear size=ButtonSize::Sm class="ms-auto">
                    <Icon icon=lucide::BRUSH_CLEANING_ICON />
                    "Clear"
                </SignaturePadClear>
            </div>
            <SignaturePadArea class="h-48">
                <SignaturePadGuide />
                <SignaturePadPlaceholder>"Draw your signature"</SignaturePadPlaceholder>
            </SignaturePadArea>
        </SignaturePad>
    }
}
