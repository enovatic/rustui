use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CHoverCard6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Hover Card Example"</DialogTitle>
                        <DialogDescription>
                            "Hover over the button below to see the hover card."
                        </DialogDescription>
                    </DialogHeader>
                    <HoverCard>
                        <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                            "Hover me"
                        </HoverCardTrigger>
                        <HoverCardContent>
                            <div class="flex flex-col gap-1">
                                <h4 class="font-medium">"Hover Card"</h4>
                                <p class="text-muted-foreground">
                                    "This hover card appears inside a dialog. Hover over the button to see it."
                                </p>
                            </div>
                        </HoverCardContent>
                    </HoverCard>
                </DialogContent>
            </Dialog>
        </div>
    }
}
