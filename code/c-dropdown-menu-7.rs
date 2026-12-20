use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu7() -> impl IntoView {
    let position = RwSignal::new("bottom".to_string());
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Radio Group"
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Panel Position"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup value=position on_value_change=move |next| position.set(next)>
                            <DropdownMenuRadioItem value="top">
                                <Icon icon=lucide::ARROW_UP_ICON />
                                "Top"
                            </DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="bottom">
                                <Icon icon=lucide::ARROW_DOWN_ICON />
                                "Bottom"
                            </DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="right" disabled=true>
                                <Icon icon=lucide::ARROW_RIGHT_ICON />
                                "Right"
                            </DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
