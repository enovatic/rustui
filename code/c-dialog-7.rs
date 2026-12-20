use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDialog7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Delete Item"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <div class="flex items-start gap-3">
                            <div class="bg-destructive/10 text-destructive rounded-full flex size-10 shrink-0 items-center justify-center">
                                <Icon icon=lucide::ALERT_TRIANGLE_ICON class="size-5" />
                            </div>
                            <div class="flex flex-col gap-1">
                                <DialogTitle>"Are you sure?"</DialogTitle>
                                <DialogDescription>
                                    "This action cannot be undone. This will permanently delete the item and remove all associated data from our servers."
                                </DialogDescription>
                            </div>
                        </div>
                    </DialogHeader>
                    <DialogFooter>
                        <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Cancel"
                        </DialogClose>
                        <Button variant=ButtonVariant::Destructive>"Delete"</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
