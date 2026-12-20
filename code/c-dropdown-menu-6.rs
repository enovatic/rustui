use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu6() -> impl IntoView {
    let show_status_bar = RwSignal::new(true);
    let show_activity_bar = RwSignal::new(false);
    let show_panel = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Checkboxes"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="min-w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                        <DropdownMenuCheckboxItem checked=show_status_bar on_checked_change=move |next| show_status_bar.set(next)>
                            <Icon icon=lucide::LAYOUT_ICON />
                            "Status Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=show_activity_bar on_checked_change=move |next| show_activity_bar.set(next) disabled=true>
                            <Icon icon=lucide::ACTIVITY_ICON />
                            "Activity Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=show_panel on_checked_change=move |next| show_panel.set(next)>
                            <Icon icon=lucide::PANEL_LEFT_ICON />
                            "Panel"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
