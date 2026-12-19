// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/input-group (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup2() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <InputGroup>
                <InputGroupInput attr:placeholder="Disabled field" disabled=true />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup3() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <InputGroup>
                <InputGroupInput attr:placeholder="Invalid field" attr:aria-invalid="true" />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput r#type="email" attr:placeholder="you@example.com" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::MAIL_ICON />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup6() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::MIC_ICON />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Listening..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::RADIO_ICON class="text-destructive animate-pulse" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="example.com" />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="username" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText>"@gmail.com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup9() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"$"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput r#type="number" attr:placeholder="0.00" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText>"USD"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup10() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Query..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton>"Search"</InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup11() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:value="https://reui.com/share" attr:readonly="" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs on:click=move |_| { toast::success("Copied to clipboard").show(); }>
                        <Icon icon=lucide::COPY_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup12() -> impl IntoView {
    let country = RwSignal::new("+1".to_string());
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs)>
                            <span class="tabular-nums">{move || country.get()}</span>
                            <Icon icon=lucide::CHEVRON_DOWN_ICON />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start class="min-w-24">
                            <DropdownMenuItem on:click=move |_| country.set("+1".to_string())>
                                "+1 (US)"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| country.set("+44".to_string())>
                                "+44 (UK)"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| country.set("+61".to_string())>
                                "+61 (AU)"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput r#type="tel" attr:placeholder="123 456 7890" />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup13() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Search documentation..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Kbd>"⌘K"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup14() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput r#type="number" attr:value="5000" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <TooltipProvider>
                        <Tooltip>
                            <TooltipTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)>
                                <Icon icon=lucide::INFO_ICON />
                            </TooltipTrigger>
                            <TooltipContent>"Monthly request limit"</TooltipContent>
                        </Tooltip>
                    </TooltipProvider>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup15() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <InputGroup>
                <InputGroupInput attr:value="shadcn_ui" disabled=true />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup16() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup class="h-auto">
                <InputGroupInput attr:placeholder="First name" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockStart>
                    <InputGroupText class="font-medium">"User Profile"</InputGroupText>
                    <Icon icon=lucide::INFO_ICON class="ml-auto" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup17() -> impl IntoView {
    let value = RwSignal::new("".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Description..." prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:maxlength="140" class="min-h-16 pb-12">
                    {move || value.get()}
                </InputGroupTextarea>
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <InputGroupText class="text-muted-foreground text-xs">
                        {move || (value.get().encode_utf16().count() as i32).to_string()}
                        "/"
                        {"140"}
                        {" characters"}
                    </InputGroupText>
                    <Icon icon=lucide::INFO_ICON class="text-muted-foreground ml-auto" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup18() -> impl IntoView {
    let model = RwSignal::new("GPT-4o".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Ask AI anything..." class="min-h-24 pb-12" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <div class="flex items-center gap-1">
                        <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs>
                            <Icon icon=lucide::PLUS_ICON class="size-4" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs>
                            <Icon icon=lucide::MIC_ICON class="size-4" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Ghost class="h-7 px-2 text-xs">
                            <Icon icon=lucide::GLOBE_ICON class="mr-1 size-3.5" />
                            "Search"
                        </InputGroupButton>
                        <DropdownMenu>
                            <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("h-7 px-2 text-xs")>
                                <Kbd class="border-border rounded-sm border">"Σ"</Kbd>
                                {move || model.get()}
                                <Icon icon=lucide::CHEVRON_DOWN_ICON class="ml-1 size-3.5 opacity-60" />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::Start class="min-w-32">
                                <DropdownMenuItem on:click=move |_| model.set("GPT-4o".to_string())>
                                    "GPT-4o"
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| model.set("GPT-4".to_string())>
                                    "GPT-4"
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| model.set("Claude 3.5".to_string())>
                                    "Claude 3.5"
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                    <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::IconXs class="ml-auto">
                        <Icon icon=lucide::ARROW_UP_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup19() -> impl IntoView {
    let model = RwSignal::new("GPT-4o".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup class="bg-background">
                <InputGroupAddon align=InputGroupAddonAlign::BlockStart class="gap-2 px-3 pt-3">
                    <InputGroupButton variant=ButtonVariant::Outline size=InputGroupButtonSize::IconXs>
                        <Icon icon=lucide::AT_SIGN_ICON class="size-3.5" />
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Outline>
                        <Icon icon=lucide::PAPERCLIP_ICON class="size-3.5 not-only:rotate-45" />
                        "1"
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Outline>
                        <Icon icon=lucide::FILE_TEXT_ICON class="size-3.5 not-only:rotate-45" />
                        "1 Tab"
                    </InputGroupButton>
                </InputGroupAddon>
                <InputGroupTextarea attr:placeholder="Plan, search, build anything" class="min-h-24 border-none py-4 shadow-none focus-visible:ring-0" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd class="px-3 pb-3">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Secondary, InputGroupButtonSize::Sm)>
                            {move || model.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start>
                            <DropdownMenuItem on:click=move |_| model.set("GPT-4o".to_string())>
                                "GPT-4o"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| model.set("Claude 3.5 Sonnet".to_string())>
                                "Claude 3.5 Sonnet"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <div class="ml-auto flex items-center gap-2">
                        <InputGroupButton variant=ButtonVariant::Secondary size=InputGroupButtonSize::IconSm>
                            <Icon icon=lucide::IMAGE_ICON class="text-muted-foreground" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::IconSm>
                            <Icon icon=lucide::CORNER_DOWN_LEFT_ICON />
                        </InputGroupButton>
                    </div>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup20() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="search-input">"Search Components"</FieldLabel>
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON class="text-muted-foreground" />
                </InputGroupAddon>
                <InputGroupInput attr:id="search-input" attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup21() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Component name..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::STAR_ICON class="text-muted-foreground size-4" />
                    <InputGroupButton size=InputGroupButtonSize::IconXs variant=ButtonVariant::Ghost on:click=move |_| { toast::success("Copied to clipboard").show(); }>
                        <Icon icon=lucide::COPY_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup22() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup class="gap-0">
                <InputGroupAddon>
                    <Popover>
                        <PopoverTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs).with_class("cursor-help")>
                            <Icon icon=lucide::SHIELD_CHECK_ICON class="text-emerald-500" />
                        </PopoverTrigger>
                        <PopoverContent align=Align::Start class="w-72">
                            <PopoverHeader>
                                <PopoverTitle>"Secure Connection"</PopoverTitle>
                                <PopoverDescription>
                                    "Your data is encrypted end-to-end using industry-standard protocols."
                                </PopoverDescription>
                            </PopoverHeader>
                        </PopoverContent>
                    </Popover>
                </InputGroupAddon>
                <InputGroupInput attr:value="https://reui.com" class="pl-0.5!" attr:readonly="" />
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup23() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SPARKLES_ICON class="text-emerald-500" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Ask AI to generate..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <KbdGroup>
                        <Kbd>
                            <Icon icon=lucide::COMMAND_ICON class="size-3" />
                        </Kbd>
                        <Kbd>"Enter"</Kbd>
                    </KbdGroup>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup24() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:value="reui_dev" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <div class="flex size-4 items-center justify-center rounded-full bg-emerald-500">
                        <Icon icon=lucide::CHECK_ICON class="size-3 text-white" />
                    </div>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup25() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON class="text-muted-foreground size-4" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Search logs..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText class="text-muted-foreground text-xs">"12 results"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup26() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Share your thoughts..." class="min-h-24" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <InputGroupButton variant=ButtonVariant::Secondary size=InputGroupButtonSize::Sm>
                        "Cancel"
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::Sm class="ml-auto">
                        "Post Comment"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup27() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <ButtonGroup>
                <ButtonGroupText>"https://"</ButtonGroupText>
                <InputGroup>
                    <InputGroupInput attr:placeholder="example" />
                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                        <Icon icon=lucide::INFO_ICON class="text-muted-foreground size-4" />
                    </InputGroupAddon>
                </InputGroup>
                <ButtonGroupText>".com"</ButtonGroupText>
            </ButtonGroup>
        </Field>
    }
}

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

#[component]
pub fn CInputGroup30() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon class="pr-2">
                    <InputGroupText>"€"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="0.00" class="border-border border-x" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="pl-2">
                    <InputGroupText>"EUR"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup31() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon class="pr-0 pl-3">
                    <InputGroupText class="text-muted-foreground">"€"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="0.00" class="border-border border-r" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="pl-2">
                    <InputGroupText>"EUR"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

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

#[component]
pub fn CInputGroup34() -> impl IntoView {
    view! {
        <Field class="max-w-3xl">
            <InputGroup class="bg-background rounded-full h-14 border p-1.5">
                <InputGroupAddon class="border-none pl-2">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconSm).with_class("text-muted-foreground hover:text-foreground rounded-full size-10")>
                            <Icon icon=lucide::PLUS_ICON class="size-6" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent side=Side::Top align=Align::Start side_offset=12.0 class="w-56">
                            <DropdownMenuItem>
                                <Icon icon=lucide::PAPERCLIP_ICON />
                                <span>"Add photos & files"</span>
                            </DropdownMenuItem>
                            <DropdownMenuSeparator class="-mx-3" />
                            <DropdownMenuItem>
                                <Icon icon=lucide::IMAGE_ICON />
                                <span>"Create image"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::BRAIN_ICON />
                                <span>"Thinking"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SEARCH_ICON />
                                <span>"Deep research"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SHOPPING_BAG_ICON />
                                <span>"Shopping research"</span>
                            </DropdownMenuItem>
                            <DropdownMenuSub>
                                <DropdownMenuSubTrigger>
                                    <Icon icon=lucide::SPARKLES_ICON />
                                    <span>"More"</span>
                                </DropdownMenuSubTrigger>
                                <DropdownMenuSubContent class="w-44">
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::BOOK_OPEN_ICON />
                                        <span>"Study and learn"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::GLOBE_ICON />
                                        <span>"Web search"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
                                        <span>"Canvas"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::APP_WINDOW_ICON />
                                        <span>"Explore apps"</span>
                                    </DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuSub>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Ask anything" class="placeholder:text-muted-foreground/70 border-none px-2 text-lg shadow-none focus-visible:ring-0" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-2 border-none pr-1">
                    <InputGroupButton variant=ButtonVariant::Ghost class="text-muted-foreground hover:text-foreground rounded-full size-11">
                        <Icon icon=lucide::MIC_ICON class="size-5" />
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Default class="rounded-full size-11 bg-black text-white hover:bg-black/90">
                        <Icon icon=lucide::AUDIO_LINES_ICON class="size-5" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup35() -> impl IntoView {
    let show_password = RwSignal::new(false);
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                </InputGroupAddon>
                <InputGroupInput r#type=Signal::derive(move || if show_password.get() { "text".to_string() } else { "password".to_string() }) attr:placeholder="Enter password" />
                <InputGroupButton variant=ButtonVariant::Ghost on:click=move |_| show_password.set(!show_password.get())>
                    {move || if show_password.get() { view! {
                                <Icon icon=lucide::EYE_OFF_ICON class="text-muted-foreground size-4" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::EYE_ICON class="text-muted-foreground size-4" />
                    }.into_any() }}
                </InputGroupButton>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CInputGroup36() -> impl IntoView {
    let method = RwSignal::new("GET".to_string());
    view! {
        <Field class="max-w-md">
            <InputGroup>
                <InputGroupAddon>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class(Signal::derive(move || cn!("gap-1.5 font-mono text-xs", if method.get() == "GET" { "text-emerald-600 dark:text-emerald-400" } else if method.get() == "POST" { "text-blue-500" } else if method.get() == "PUT" { "text-amber-500" } else if method.get() == "PATCH" { "text-violet-500" } else { "text-destructive" }))).attr("aria-label", Signal::derive(move || format!("HTTP method: {}", method.get())))>
                            {move || method.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start class="w-28">
                            <DropdownMenuGroup>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-emerald-600 dark:text-emerald-400")>
                                    "GET"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-blue-500")>
                                    "POST"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-amber-500")>
                                    "PUT"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-violet-500")>
                                    "PATCH"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-destructive")>
                                    "DELETE"
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput attr:value="/v1/agents/run" class="font-mono text-xs" attr:aria-label="API endpoint path" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton size=InputGroupButtonSize::Xs attr:aria-label="Send request">
                        "Send"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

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

#[component]
pub fn CInputGroup40() -> impl IntoView {
    let visibility = RwSignal::new("Private".to_string());
    view! {
        <Field class="max-w-sm">
            <InputGroup>
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <Icon icon=lucide::LINK_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:value="agentflow.ai/runbooks/q2-review" attr:aria-label="Share link" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-1">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("gap-1.5").attr("aria-label", "Select visibility")>
                            {move || visibility.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-28">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Private"</DropdownMenuItem>
                                <DropdownMenuItem>"Team"</DropdownMenuItem>
                                <DropdownMenuItem>"Public"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs attr:aria-label="Copy link">
                        <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
