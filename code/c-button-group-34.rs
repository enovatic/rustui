use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup34() -> impl IntoView {
    let active = RwSignal::new("Paths".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Routes" { "bg-muted" } else { "" })) on:click=move |_| active.set("Routes".to_string())>
                <Icon icon=lucide::ROUTE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Routes"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Paths" { "bg-muted" } else { "" })) on:click=move |_| active.set("Paths".to_string())>
                <Icon icon=lucide::WAYPOINTS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Paths"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Bot Name" { "bg-muted" } else { "" })) on:click=move |_| active.set("Bot Name".to_string())>
                <Icon icon=lucide::BOT_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Bot Name"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>"Filter by Group"</DropdownMenuItem>
                    <DropdownMenuItem>"Sort by Name"</DropdownMenuItem>
                    <DropdownMenuItem>"Export Data"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
