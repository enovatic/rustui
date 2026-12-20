use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDialog10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Session Expired"
                </DialogTrigger>
                <DialogContent show_close_button=false>
                    <DialogHeader>
                        <DialogTitle>"Session Expired"</DialogTitle>
                        <DialogDescription>
                            "Your session has timed out due to inactivity. Please sign in again to continue where you left off."
                        </DialogDescription>
                    </DialogHeader>
                    <DialogFooter>
                        <Button class="w-full">"Sign In Again"</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
