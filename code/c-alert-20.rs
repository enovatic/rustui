use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlert20() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Invert class="grid-cols-[32px_1fr] gap-x-3 border-0 shadow-none">
                        <Avatar class="border-border/10 size-8 border">
                            <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <AlertTitle class="flex items-center gap-2">
                            <span class="truncate">"Sarah Chen"</span>
                            <span class="text-invert-foreground/60 truncate font-normal">
                                "mentioned you in a comment"
                            </span>
                        </AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="bg-background/10 border-border/10">
                                "Dismiss"
                            </Button>
                            <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600">
                                "View"
                            </Button>
                        </AlertAction>
                        <AlertDescription class="text-invert-foreground/70 line-clamp-1">
                            r#""Great work on the user profile layout! I've added some suggestions for the avatar spacing.""#
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
