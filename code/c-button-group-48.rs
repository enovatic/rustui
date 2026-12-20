use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup48() -> impl IntoView {
    let view = RwSignal::new("grid".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::LIST_FILTER_ICON decorative=false attr:aria-hidden="true" />
                "Filter"
            </Button>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                "Export CSV"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("shrink-0").attr("aria-label", "More export options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                            "Export Excel"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_JSON_ICON decorative=false attr:aria-hidden="true" />
                            "Export JSON"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "Export PDF"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Grid view" class=Signal::derive(move || cn!(if view.get() == "grid" { "bg-muted" } else { "" })) on:click=move |_| view.set("grid".to_string())>
                <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="List view" class=Signal::derive(move || cn!(if view.get() == "list" { "bg-muted" } else { "" })) on:click=move |_| view.set("list".to_string())>
                <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
