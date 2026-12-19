// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/popover (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPopover1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Open Popover"
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="px-3 py-2">
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover2() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "inline start"
                </PopoverTrigger>
                <PopoverContent side=Side::InlineStart class="w-40">
                    <p>
                        "Popover on "
                        {"inline start"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "left"
                </PopoverTrigger>
                <PopoverContent side=Side::Left class="w-40">
                    <p>
                        "Popover on "
                        {"left"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "top"
                </PopoverTrigger>
                <PopoverContent side=Side::Top class="w-40">
                    <p>
                        "Popover on "
                        {"top"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "bottom"
                </PopoverTrigger>
                <PopoverContent side=Side::Bottom class="w-40">
                    <p>
                        "Popover on "
                        {"bottom"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "right"
                </PopoverTrigger>
                <PopoverContent side=Side::Right class="w-40">
                    <p>
                        "Popover on "
                        {"right"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "inline end"
                </PopoverTrigger>
                <PopoverContent side=Side::InlineEnd class="w-40">
                    <p>
                        "Popover on "
                        {"inline end"}
                    </p>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Popover"
                </PopoverTrigger>
                <PopoverContent class="w-64" align=Align::Start>
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                    <FieldGroup class="gap-2">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldLabel html_for="width" class="w-1/2">"Width"</FieldLabel>
                            <Input attr:id="width" attr:value="100%" />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldLabel html_for="height" class="w-1/2">"Height"</FieldLabel>
                            <Input attr:id="height" attr:value="25px" />
                        </Field>
                    </FieldGroup>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Start"
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-auto">
                    <p>"Aligned to start"</p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Center"
                </PopoverTrigger>
                <PopoverContent align=Align::Center class="w-auto">
                    <p>"Aligned to center"</p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "End"
                </PopoverTrigger>
                <PopoverContent align=Align::End class="w-auto">
                    <p>"Aligned to end"</p>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent class="p-4">
                    <DialogHeader>
                        <DialogTitle>"Popover Example"</DialogTitle>
                        <DialogDescription>"Click the button below to see the popover."</DialogDescription>
                    </DialogHeader>
                    <Popover>
                        <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                            "Open Popover"
                        </PopoverTrigger>
                        <PopoverContent align=Align::Start class="w-auto">
                            <PopoverHeader>
                                <PopoverTitle>"Popover in Dialog"</PopoverTitle>
                                <PopoverDescription>
                                    "This popover appears inside a dialog. Click the button to open it."
                                </PopoverDescription>
                            </PopoverHeader>
                        </PopoverContent>
                    </Popover>
                </DialogContent>
            </Dialog>
        </div>
    }
}

#[component]
pub fn CPopover6() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("h-auto justify-start py-1.5")>
                    <Avatar class="size-8">
                        <AvatarImage src="https://images.unsplash.com/photo-1539571696357-5a69c17a67c6?w=96&h=96&dpr=2&q=80" alt="Marcus Chen" />
                        <AvatarFallback>"MC"</AvatarFallback>
                    </Avatar>
                    <div class="space-y-0.5 text-left">
                        <p class="leading-none font-medium">"Marcus Chen"</p>
                        <p class="text-muted-foreground">"@mchen_design"</p>
                    </div>
                </PopoverTrigger>
                <PopoverContent class="w-64">
                    <div class="flex flex-col gap-2.5">
                        <div class="flex items-start justify-between">
                            <Avatar class="size-12">
                                <AvatarImage src="https://images.unsplash.com/photo-1539571696357-5a69c17a67c6?w=112&h=112&dpr=2&q=80" alt="Marcus Chen" />
                                <AvatarFallback>"MC"</AvatarFallback>
                            </Avatar>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Follow"</Button>
                        </div>
                        <div class="space-y-1">
                            <h4 class="leading-none font-semibold">"Marcus Chen"</h4>
                            <p class="text-muted-foreground">"@mchen_design"</p>
                        </div>
                        <p class="leading-relaxed">"Product Designer specializing in design systems."</p>
                        <div class="flex items-center gap-4">
                            <div class="flex items-center gap-1">
                                <span class="font-semibold tabular-nums">"1.2k"</span>
                                <span class="text-muted-foreground">"Followers"</span>
                            </div>
                            <div class="flex items-center gap-1">
                                <span class="font-semibold tabular-nums">"482"</span>
                                <span class="text-muted-foreground">"Following"</span>
                            </div>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover7() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("gap-2")>
                    <Icon icon=lucide::SPARKLES_ICON />
                    "AI Assistant"
                </PopoverTrigger>
                <PopoverContent class="w-80 gap-0 overflow-hidden p-0" align=Align::Center>
                    <div class="bg-primary/5 border-primary/10 border-b p-2">
                        <div class="text-primary flex items-center gap-2 font-semibold">
                            <Icon icon=lucide::SPARKLES_ICON class="size-4" />
                            <span>"Smart Suggestions"</span>
                        </div>
                    </div>
                    <div class="space-y-3 p-2">
                        <p class="text-muted-foreground leading-relaxed">
                            "Our AI analyzes your workflow to provide tailored recommendations. It helps you automate repetitive tasks and optimizes your design process in real-time."
                        </p>
                        <div class="grid grid-cols-2 items-center gap-2">
                            <Button size=ButtonSize::Sm>"Enable AI"</Button>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Learn more"</Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover8() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Preview Media"
                </PopoverTrigger>
                <PopoverContent class="w-[320px] gap-0 overflow-hidden p-0" align=Align::End>
                    <div class="bg-muted aspect-video w-full overflow-hidden">
                        <img src="https://picsum.photos/1000/800?grayscale&random=10" alt="Website Template Preview" width="320" height="180" class="h-full w-full object-cover transition-transform duration-500 hover:scale-105" />
                    </div>
                    <div class="space-y-3 p-2">
                        <div class="space-y-1 pt-1">
                            <h4 class="text-sm leading-none font-semibold">"Portfolio Pro"</h4>
                            <p class="text-muted-foreground text-xs">
                                "Premium photography template with dark mode."
                            </p>
                        </div>
                        <div class="grid grid-cols-2 items-center gap-2">
                            <Button size=ButtonSize::Sm class="flex-1">"Install Template"</Button>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline attr:aria-label="View demo in new tab">
                                "Learn more"
                                <Icon icon=lucide::EXTERNAL_LINK_ICON />
                            </Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}

#[component]
pub fn CPopover11() -> impl IntoView {
    let current_step = RwSignal::new(0);
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    <Icon icon=lucide::COMPASS_ICON decorative=false attr:aria-hidden="true" />
                    "Feature Tour"
                </PopoverTrigger>
                <PopoverContent class="w-72 gap-2 px-3 pt-3 pb-2" side=Side::Top side_offset=8.0>
                    <div class="space-y-2">
                        <p class="leading-tight font-medium">
                            {move || if current_step.get() == 0 { "Invite Your Team" } else if current_step.get() == 1 { "Create a Project" } else if current_step.get() == 2 { "Connect Integrations" } else { "Set Up Notifications" }}
                        </p>
                        <p class="text-muted-foreground">
                            {move || if current_step.get() == 0 { "Add team members by email to collaborate on projects in real time. Assign roles and manage permissions from the team settings." } else if current_step.get() == 1 { "Set up your first project with a name, description, and timeline. Choose from templates or start from scratch." } else if current_step.get() == 2 { "Link tools like GitHub, Slack, and Figma to streamline your workflow and keep everything in sync." } else { "Customize which events trigger alerts — mentions, due dates, status changes, and deployment updates." }}
                        </p>
                    </div>
                    <div class="flex items-center justify-between">
                        <span class="text-muted-foreground">
                            {move || (current_step.get() + 1).to_string()}
                            " of "
                            {"4"}
                        </span>
                        <div class="flex gap-0.5">
                            <Button attr:aria-label="Previous step" class="size-6" disabled=Signal::derive(move || current_step.get() == 0) on:click=move |_| { if current_step.get() > 0 { current_step.set(current_step.get() - 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                            <Button attr:aria-label="Next step" class="size-6" disabled=Signal::derive(move || current_step.get() == 3) on:click=move |_| { if current_step.get() < 3 { current_step.set(current_step.get() + 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
