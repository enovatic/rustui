use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlert19() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="grid-cols-[32px_1fr] gap-x-3 border-0 shadow-none">
                        <Avatar class="size-8 border">
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                        <AlertTitle class="flex items-center gap-2">
                            <span class="truncate">"Alex Johnson"</span>
                            <span class="text-muted-foreground truncate font-normal">
                                "sent you a message"
                            </span>
                        </AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Outline>"View"</Button>
                            <Button size=ButtonSize::Xs>"Reply"</Button>
                        </AlertAction>
                        <AlertDescription class="line-clamp-1">
                            r#""Hey! I've finished the draft for the new design system. Let me know what you think when you have a moment.""#
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
