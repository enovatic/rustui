use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTooltip12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger class="cursor-not-allowed" render=As::span()>
                    <Button variant=ButtonVariant::Outline disabled=true>"Delete Project"</Button>
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"You need admin access to delete projects"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
