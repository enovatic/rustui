use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField9() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <FieldGroup>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-first">"First Name"</FieldLabel>
                    <Input attr:id="resp-first" attr:placeholder="First name" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-last">"Last Name"</FieldLabel>
                    <Input attr:id="resp-last" attr:placeholder="Last name" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-email">"Email"</FieldLabel>
                    <Input attr:id="resp-email" r#type="email" attr:placeholder="you@example.com" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-role">"Role"</FieldLabel>
                    <Select default_value="member">
                        <SelectTrigger id="resp-role">
                            <SelectValue placeholder="Select role" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="admin">"Admin"</SelectItem>
                            <SelectItem value="member">"Member"</SelectItem>
                            <SelectItem value="viewer">"Viewer"</SelectItem>
                        </SelectContent>
                    </Select>
                </Field>
                <FieldSeparator />
                <FieldDescription>
                    "The invited member will receive an email with a link to join."
                </FieldDescription>
                <div class="flex justify-end gap-2">
                    <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                    <Button>"Send Invite"</Button>
                </div>
            </FieldGroup>
        </div>
    }
}
