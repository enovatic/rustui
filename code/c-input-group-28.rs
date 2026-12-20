use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup28() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Enter file name" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)>
                            <Icon icon=lucide::MORE_HORIZONTAL_ICON class="size-4" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End>
                            <DropdownMenuItem>"Rename"</DropdownMenuItem>
                            <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                            <DropdownMenuItem class="text-destructive">"Delete"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
