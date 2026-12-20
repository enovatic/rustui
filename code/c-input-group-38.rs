use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup38() -> impl IntoView {
    let search_query = RwSignal::new("".to_string());
    let region = RwSignal::new("Global".to_string());
    view! {
        <Field class="max-w-sm">
            <InputGroup>
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Search companies..." prop:value=move || search_query.get() attr:value=move || search_query.get() on:input=move |ev| search_query.set(event_target_value(&ev)) />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-1">
                    {move || (search_query.get().encode_utf16().count() as i32 > 0).then(|| view! {
                            <InputGroupButton attr:aria-label="Clear search" size=InputGroupButtonSize::IconXs variant=ButtonVariant::Ghost on:click=move |_| search_query.set("".to_string())>
                                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                            </InputGroupButton>
                    })}
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("gap-1.5").attr("aria-label", "Select region")>
                            <Icon icon=lucide::GLOBE_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            {move || region.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-32">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Global"</DropdownMenuItem>
                                <DropdownMenuItem>"United States"</DropdownMenuItem>
                                <DropdownMenuItem>"Europe"</DropdownMenuItem>
                                <DropdownMenuItem>"APAC"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
