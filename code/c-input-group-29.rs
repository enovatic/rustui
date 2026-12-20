use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup29() -> impl IntoView {
    let category = RwSignal::new("Category".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup class="rounded-full">
                <InputGroupInput attr:placeholder="Search products" class="rounded-full px-5" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("h-7 rounded-full px-3 text-xs")>
                            {move || category.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON class="ml-1 size-3.5 opacity-60" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="min-w-32">
                            <DropdownMenuItem on:click=move |_| category.set("Electronics".to_string())>
                                "Electronics"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| category.set("Clothing".to_string())>
                                "Clothing"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| category.set("Home".to_string())>
                                "Home"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
