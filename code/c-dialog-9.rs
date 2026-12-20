use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDialog9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Keyboard Shortcuts"
                </DialogTrigger>
                <DialogContent class="sm:max-w-lg">
                    <DialogHeader>
                        <DialogTitle>"Keyboard Shortcuts"</DialogTitle>
                        <DialogDescription>
                            "Quick reference for commonly used keyboard shortcuts."
                        </DialogDescription>
                    </DialogHeader>
                    <div class="grid grid-cols-2 gap-x-6 gap-y-3">
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Search"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"K"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Bold"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"B"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Italic"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"I"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Save"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"S"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Undo"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"Z"</Kbd>
                                </div>
                            </div>
                        </div>
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Redo"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"⇧"</Kbd>
                                    <Kbd>"Z"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"New File"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"N"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Quick Open"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"P"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Toggle Comment"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"/"</Kbd>
                                </div>
                            </div>
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-sm">"Duplicate Line"</span>
                                <div class="flex gap-1">
                                    <Kbd>"⌘"</Kbd>
                                    <Kbd>"D"</Kbd>
                                </div>
                            </div>
                        </div>
                    </div>
                    <DialogFooter>
                        <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Close"
                        </DialogClose>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
