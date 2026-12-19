// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/kbd (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CKbd1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Kbd>"Ctrl"</Kbd>
            <Kbd>"⌘K"</Kbd>
            <Kbd>"Ctrl + B"</Kbd>
        </div>
    }
}

#[component]
pub fn CKbd2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <KbdGroup>
                <Kbd>"Ctrl"</Kbd>
                <Kbd>"Shift"</Kbd>
                <Kbd>"P"</Kbd>
            </KbdGroup>
        </div>
    }
}

#[component]
pub fn CKbd3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <KbdGroup>
                <Kbd>
                    <Icon icon=lucide::ARROW_LEFT_ICON />
                    "Left"
                </Kbd>
                <Kbd>
                    <Icon icon=lucide::CIRCLE_DASHED_ICON />
                    "Voice Enabled"
                </Kbd>
            </KbdGroup>
        </div>
    }
}

#[component]
pub fn CKbd4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <InputGroup class="max-w-xs">
                <InputGroupInput attr:placeholder="Search…" />
                <InputGroupAddon>
                    <Kbd>"Space"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}

#[component]
pub fn CKbd5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm)>
                    <Icon icon=lucide::SAVE_ICON />
                </TooltipTrigger>
                <TooltipContent class="pr-1.5">
                    <div class="flex items-center gap-2">
                        "Save Changes "
                        <Kbd>"S"</Kbd>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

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
