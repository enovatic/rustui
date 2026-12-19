// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/sheet (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSheet1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Show Sheet"
                </SheetTrigger>
                <SheetContent>
                    <SheetHeader>
                        <SheetTitle>"Edit profile"</SheetTitle>
                        <SheetDescription>
                            "Make changes to your profile here. Click save when you're done."
                        </SheetDescription>
                    </SheetHeader>
                    <div class="p-4">
                        <FieldGroup>
                            <Field>
                                <FieldLabel html_for="name">"Name"</FieldLabel>
                                <Input attr:id="name" attr:value="John Doe" />
                            </Field>
                            <Field>
                                <FieldLabel html_for="username">"Username"</FieldLabel>
                                <Input attr:id="username" attr:value="@john-doe" />
                            </Field>
                        </FieldGroup>
                    </div>
                    <SheetFooter>
                        <Button r#type="submit">"Save changes"</Button>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Cancel"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        </div>
    }
}

#[component]
pub fn CSheet2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "With No Close Button"
                </SheetTrigger>
                <SheetContent show_close_button=false>
                    <SheetHeader>
                        <SheetTitle>"Edit profile"</SheetTitle>
                        <SheetDescription>
                            "Make changes to your profile here. Click save when you're done."
                        </SheetDescription>
                    </SheetHeader>
                    <div class="p-4">
                        <FieldGroup>
                            <Field>
                                <FieldLabel html_for="name">"Name"</FieldLabel>
                                <Input attr:id="name" attr:value="John Doe" />
                            </Field>
                            <Field>
                                <FieldLabel html_for="username">"Username"</FieldLabel>
                                <Input attr:id="username" attr:value="@john-doe" />
                            </Field>
                        </FieldGroup>
                    </div>
                    <SheetFooter>
                        <Button r#type="submit">"Save changes"</Button>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Cancel"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        </div>
    }
}

#[component]
pub fn CSheet3() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("capitalize")>
                    "top"
                </SheetTrigger>
                <SheetContent side=Side::Top class="data-[side=bottom]:max-h-[50vh] data-[side=top]:max-h-[50vh]">
                    <SheetHeader>
                        <SheetTitle>
                            "Sheet Side: "
                            {"top"}
                        </SheetTitle>
                        <SheetDescription>
                            "This sheet opens from the "
                            {"top"}
                            {" side of the screen."}
                        </SheetDescription>
                    </SheetHeader>
                    <div class="text-muted-foreground p-4 text-sm">
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                    </div>
                    <SheetFooter>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Close"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("capitalize")>
                    "right"
                </SheetTrigger>
                <SheetContent side=Side::Right class="data-[side=bottom]:max-h-[50vh] data-[side=top]:max-h-[50vh]">
                    <SheetHeader>
                        <SheetTitle>
                            "Sheet Side: "
                            {"right"}
                        </SheetTitle>
                        <SheetDescription>
                            "This sheet opens from the "
                            {"right"}
                            {" side of the screen."}
                        </SheetDescription>
                    </SheetHeader>
                    <div class="text-muted-foreground p-4 text-sm">
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                    </div>
                    <SheetFooter>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Close"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("capitalize")>
                    "bottom"
                </SheetTrigger>
                <SheetContent side=Side::Bottom class="data-[side=bottom]:max-h-[50vh] data-[side=top]:max-h-[50vh]">
                    <SheetHeader>
                        <SheetTitle>
                            "Sheet Side: "
                            {"bottom"}
                        </SheetTitle>
                        <SheetDescription>
                            "This sheet opens from the "
                            {"bottom"}
                            {" side of the screen."}
                        </SheetDescription>
                    </SheetHeader>
                    <div class="text-muted-foreground p-4 text-sm">
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                    </div>
                    <SheetFooter>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Close"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("capitalize")>
                    "left"
                </SheetTrigger>
                <SheetContent side=Side::Left class="data-[side=bottom]:max-h-[50vh] data-[side=top]:max-h-[50vh]">
                    <SheetHeader>
                        <SheetTitle>
                            "Sheet Side: "
                            {"left"}
                        </SheetTitle>
                        <SheetDescription>
                            "This sheet opens from the "
                            {"left"}
                            {" side of the screen."}
                        </SheetDescription>
                    </SheetHeader>
                    <div class="text-muted-foreground p-4 text-sm">
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                        <p class="mb-2">"Lorem ipsum dolor sit amet, consectetur adipiscing elit."</p>
                    </div>
                    <SheetFooter>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Close"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        </div>
    }
}

#[component]
pub fn CSheet4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Sheet>
                <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Scrollable Sheet"
                </SheetTrigger>
                <SheetContent class="flex flex-col gap-0 space-y-0">
                    <SheetHeader>
                        <SheetTitle>"Scrollable Content"</SheetTitle>
                        <SheetDescription>"Description of the scrollable content."</SheetDescription>
                    </SheetHeader>
                    <ScrollArea class="min-h-0 flex-1">
                        <div class="space-y-4 px-4">
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                            <p class="text-muted-foreground text-sm">
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
                            </p>
                        </div>
                    </ScrollArea>
                    <SheetFooter>
                        <Button r#type="submit">"Save changes"</Button>
                        <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                            "Cancel"
                        </SheetClose>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        </div>
    }
}
