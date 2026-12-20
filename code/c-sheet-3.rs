use leptos::prelude::*;
use rustui::*;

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
