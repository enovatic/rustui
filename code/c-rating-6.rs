use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating6() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs space-y-4">
            <div class="flex flex-col items-center gap-2">
                <span class="text-3xl font-semibold">"4.6"</span>
                <Rating rating=4.6 size=RatingSize::Sm />
                <span class="text-muted-foreground text-xs">"Based on 200 reviews"</span>
            </div>
            <Separator />
            <div class="space-y-2">
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"5"</span>
                    <Progress value=62.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"124"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"4"</span>
                    <Progress value=22.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"45"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"3"</span>
                    <Progress value=9.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"18"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"2"</span>
                    <Progress value=4.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"8"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"1"</span>
                    <Progress value=3.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"5"</span>
                </div>
            </div>
        </div>
    }
}
