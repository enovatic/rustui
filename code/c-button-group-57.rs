use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup57() -> impl IntoView {
    let active = RwSignal::new("review".to_string());
    let limit = RwSignal::new("10k credits".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "assist" { "bg-muted" } else { "" })) on:click=move |_| active.set("assist".to_string())>
                <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Assist"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "review" { "bg-muted" } else { "" })) on:click=move |_| active.set("review".to_string())>
                <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Review"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "auto" { "bg-muted" } else { "" })) on:click=move |_| active.set("auto".to_string())>
                <Icon icon=lucide::ZAP_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Auto"
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("gap-1.5 text-xs").attr("aria-label", "Select credit cap")>
                    {move || limit.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-32">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| limit.set("2k credits".to_string())>
                            "2k credits"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| limit.set("10k credits".to_string())>
                            "10k credits"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| limit.set("Unlimited".to_string())>
                            "Unlimited"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
