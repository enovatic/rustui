use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider10() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <Label class="text-sm font-medium">"Duration (months)"</Label>
            <Slider default_value=5.0 max=12.0 />
            <span aria-hidden="true" class="text-muted-foreground flex w-full items-center justify-between gap-1 px-2.5 text-xs font-medium">
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"0"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"1"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"2"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"3"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"4"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"5"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"6"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"7"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"8"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"9"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"10"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"11"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"12"</span>
                </span>
            </span>
        </div>
    }
}
