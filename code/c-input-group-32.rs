use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup32() -> impl IntoView {
    let role = RwSignal::new("Admin".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon class="pr-1">
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/shadcn.png" alt="Avatar" />
                        <AvatarFallback>"LR"</AvatarFallback>
                    </Avatar>
                </InputGroupAddon>
                <InputGroupInput attr:value="@shadcn" class="pl-1!" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("h-7 text-xs")>
                            {move || role.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON class="size-3.5 opacity-60" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="min-w-32">
                            <DropdownMenuItem on:click=move |_| role.set("Admin".to_string())>
                                "Admin"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| role.set("Member".to_string())>
                                "Member"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| role.set("Viewer".to_string())>
                                "Viewer"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
