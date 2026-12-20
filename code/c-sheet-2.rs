use leptos::prelude::*;
use rustui::*;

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
