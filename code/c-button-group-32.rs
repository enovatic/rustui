use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup32() -> impl IntoView {
    let view = RwSignal::new("list".to_string());
    view! {
        <div class="flex items-center gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Sort")>
                    <Icon icon=lucide::LIST_FILTER_ICON />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="min-w-40">
                    <DropdownMenuItem>"Newest"</DropdownMenuItem>
                    <DropdownMenuItem>"Oldest"</DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>"Recently Updated"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon class=Signal::derive(move || cn!(if view.get() == "grid" { "bg-muted" } else { "" })) on:click=move |_| view.set("grid".to_string()) attr:aria-label="Grid view">
                    <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon class=Signal::derive(move || cn!(if view.get() == "list" { "bg-muted" } else { "" })) on:click=move |_| view.set("list".to_string()) attr:aria-label="List view">
                    <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>
                    "Add New..."
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="opacity-60" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Project"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Domain"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Team"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
