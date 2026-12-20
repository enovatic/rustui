use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDialog4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "No Close Button"
                </DialogTrigger>
                <DialogContent show_close_button=false>
                    <DialogHeader>
                        <DialogTitle>"No Close Button"</DialogTitle>
                        <DialogDescription>
                            "This dialog doesn't have a close button in the top-right corner."
                        </DialogDescription>
                    </DialogHeader>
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
