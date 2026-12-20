use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CKbd6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col">
            <p class="mb-3 text-sm font-medium">"Keyboard Shortcuts"</p>
            <Separator />
            <div class="flex flex-col">
                <div class="flex items-center justify-between border-b py-2.5 last:border-b-0">
                    <span class="text-muted-foreground text-sm">"Search"</span>
                    <KbdGroup>
                        <Kbd>"⌘"</Kbd>
                        <Kbd>"K"</Kbd>
                    </KbdGroup>
                </div>
                <div class="flex items-center justify-between border-b py-2.5 last:border-b-0">
                    <span class="text-muted-foreground text-sm">"New File"</span>
                    <KbdGroup>
                        <Kbd>"⌘"</Kbd>
                        <Kbd>"N"</Kbd>
                    </KbdGroup>
                </div>
                <div class="flex items-center justify-between border-b py-2.5 last:border-b-0">
                    <span class="text-muted-foreground text-sm">"Save"</span>
                    <KbdGroup>
                        <Kbd>"⌘"</Kbd>
                        <Kbd>"S"</Kbd>
                    </KbdGroup>
                </div>
                <div class="flex items-center justify-between border-b py-2.5 last:border-b-0">
                    <span class="text-muted-foreground text-sm">"Undo"</span>
                    <KbdGroup>
                        <Kbd>"⌘"</Kbd>
                        <Kbd>"Z"</Kbd>
                    </KbdGroup>
                </div>
                <div class="flex items-center justify-between border-b py-2.5 last:border-b-0">
                    <span class="text-muted-foreground text-sm">"Redo"</span>
                    <KbdGroup>
                        <Kbd>"⌘"</Kbd>
                        <Kbd>"⇧"</Kbd>
                        <Kbd>"Z"</Kbd>
                    </KbdGroup>
                </div>
            </div>
        </div>
    }
}
