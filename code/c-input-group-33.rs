use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup33() -> impl IntoView {
    let visibility = RwSignal::new("Personal".to_string());
    view! {
        <Field class="max-w-3xl">
            <InputGroup class="bg-background h-auto items-start p-3 pl-4">
                <InputGroupAddon class="border-border bg-muted mt-1.5 inline-flex size-8 items-center justify-center rounded-md border p-0">
                    <Icon icon=lucide::LAYERS_ICON class="text-muted-foreground size-4" />
                </InputGroupAddon>
                <div class="flex flex-1 flex-col pt-2.5 pl-1">
                    <InputGroupInput attr:placeholder="Enter project name..." class="h-10 border-none text-base shadow-none focus-visible:ring-0" />
                    <InputGroupTextarea attr:placeholder="Description as multiple lines of text are supported..." class="text-muted-foreground min-h-16 border-none text-sm shadow-none focus-visible:ring-0" />
                </div>
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-2 border-none">
                    <InputGroupText class="text-muted-foreground text-sm whitespace-nowrap">
                        "Save to"
                    </InputGroupText>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Outline, InputGroupButtonSize::Sm).with_class("h-8 gap-2 font-normal")>
                            <Icon icon=lucide::LOCK_ICON class="size-3.5" />
                            {move || visibility.get()}
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End>
                            <DropdownMenuItem on:click=move |_| visibility.set("Personal".to_string())>
                                "Personal"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| visibility.set("Team".to_string())>
                                "Team"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| visibility.set("Public".to_string())>
                                "Public"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <div class="bg-border mx-1 h-4 w-px self-center" />
                    <InputGroupButton variant=ButtonVariant::Secondary size=InputGroupButtonSize::Sm>
                        "Cancel"
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::Sm>
                        "Save"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
