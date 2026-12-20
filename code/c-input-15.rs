use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput15() -> impl IntoView {
    view! {
        <form class="w-full">
            <FieldGroup>
                <div class="grid grid-cols-2 gap-4">
                    <Field>
                        <FieldLabel html_for="form-phone">"Phone"</FieldLabel>
                        <Input attr:id="form-phone" r#type="tel" attr:placeholder="+1 (555) 123-4567" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="form-country">"Country"</FieldLabel>
                        <Select default_value="us">
                            <SelectTrigger id="form-country">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="us">"United States"</SelectItem>
                                <SelectItem value="uk">"United Kingdom"</SelectItem>
                                <SelectItem value="ca">"Canada"</SelectItem>
                            </SelectContent>
                        </Select>
                    </Field>
                </div>
                <Field>
                    <FieldLabel html_for="form-address">"Address"</FieldLabel>
                    <Input attr:id="form-address" r#type="text" attr:placeholder="123 Main St" />
                </Field>
                <div class="flex justify-end gap-3 pt-4">
                    <Button r#type="button" variant=ButtonVariant::Outline>"Cancel"</Button>
                    <Button r#type="submit">"Submit"</Button>
                </div>
            </FieldGroup>
        </form>
    }
}
