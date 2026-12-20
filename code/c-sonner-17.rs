use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner17() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] flex-col gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex items-center justify-between">
                                <p class="text-sm font-semibold">"Pull Request #284"</p>
                                <span class="text-invert-foreground/40 text-xs">"2m ago"</span>
                            </div>
                            <p class="text-invert-foreground/70 text-sm">
                                "All reviewers approved. Ready to merge into"
                                {" "}
                                <code class="bg-background/10 rounded px-1 py-0.5 font-mono text-xs">
                                    "main"
                                </code>
                            </p>
                            <Separator class="bg-border/10" />
                            <div class="flex items-center justify-between">
                                <div class="flex -space-x-2">
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback class="text-[10px]">"DK"</AvatarFallback>
                                    </Avatar>
                                </div>
                                <div class="flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "View"
                                    </Button>
                                    <Button size=ButtonSize::Xs class="border-green-800 bg-green-500 text-white hover:border-green-900 hover:bg-green-600" on:click=move |_| {
                                            toast::dismiss();
                                            toast::success("Merged successfully").show();
                                        }>
                                        "Merge"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "PR Merge Toast"
            </Button>
        </div>
    }
}
