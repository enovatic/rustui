use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup44() -> impl IntoView {
    let stage_index = RwSignal::new(2);
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Previous stage" disabled=Signal::derive(move || stage_index.get() == 0) on:click=move |_| stage_index.set(stage_index.get() - 1)>
                <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("min-w-36 justify-between")>
                    <span class="truncate">
                        {move || if stage_index.get() == 0 { "Lead" } else if stage_index.get() == 1 { "Qualified" } else if stage_index.get() == 2 { "Proposal" } else if stage_index.get() == 3 { "Negotiation" } else { "Closed Won" }}
                    </span>
                    <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 shrink-0 opacity-50" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-44">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Jump to stage"</DropdownMenuLabel>
                        <DropdownMenuItem on:click=move |_| stage_index.set(0)>
                            "Lead"
                            {move || (stage_index.get() == 0).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(1)>
                            "Qualified"
                            {move || (stage_index.get() == 1).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(2)>
                            "Proposal"
                            {move || (stage_index.get() == 2).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(3)>
                            "Negotiation"
                            {move || (stage_index.get() == 3).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(4)>
                            "Closed Won"
                            {move || (stage_index.get() == 4).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Next stage" disabled=Signal::derive(move || stage_index.get() == 4) on:click=move |_| stage_index.set(stage_index.get() + 1)>
                <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
