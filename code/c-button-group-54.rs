use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup54() -> impl IntoView {
    let service = RwSignal::new("Resend API".to_string());
    let environment = RwSignal::new("Production".to_string());
    let version = RwSignal::new("v2".to_string());
    view! {
        <ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("h-7 gap-1.5 text-xs font-normal").attr("aria-label", "Select API service")>
                    <Icon icon=lucide::CODE2_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                    {move || service.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| service.set("Resend API".to_string())>
                            "Resend API"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| service.set("Stripe API".to_string())>
                            "Stripe API"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| service.set("GitHub API".to_string())>
                            "GitHub API"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("text-muted-foreground h-7 gap-1 text-xs font-normal").attr("aria-label", "Select environment")>
                    {move || environment.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-36">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| environment.set("Production".to_string())>
                            "Production"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| environment.set("Staging".to_string())>
                            "Staging"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| environment.set("Development".to_string())>
                            "Development"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("text-muted-foreground h-7 gap-1 font-mono text-xs").attr("aria-label", "Select API version")>
                    {move || version.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-24">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| version.set("v2".to_string())>
                            <span class="font-mono">"v2"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| version.set("v1".to_string())>
                            <span class="font-mono">"v1"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| version.set("beta".to_string())>
                            <span class="font-mono">"beta"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
