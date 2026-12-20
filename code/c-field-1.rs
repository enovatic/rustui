use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="profile-name">
                        "Full Name "
                        <span class="text-destructive">"*"</span>
                    </FieldLabel>
                    <Input attr:id="profile-name" attr:placeholder="Enter your full name" attr:required="" />
                    <FieldDescription>"This name will be displayed on your public profile."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel html_for="profile-username">"Username"</FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <InputGroupText>"@"</InputGroupText>
                        </InputGroupAddon>
                        <InputGroupInput attr:id="profile-username" attr:placeholder="username" />
                    </InputGroup>
                    <FieldDescription class="text-success">"Username is available."</FieldDescription>
                </Field>
                <Field attr:data-invalid="true">
                    <FieldLabel html_for="profile-email">"Email Address"</FieldLabel>
                    <InputGroup>
                        <InputGroupInput attr:id="profile-email" attr:placeholder="email" />
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            <InputGroupText>"@gmail.com"</InputGroupText>
                        </InputGroupAddon>
                    </InputGroup>
                    <FieldDescription>"Please enter a valid email address."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}
