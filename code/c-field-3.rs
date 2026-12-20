use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="plan-selection">"Subscription Plan"</FieldLabel>
                    <Select default_value="pro">
                        <SelectTrigger id="plan-selection">
                            <SelectValue placeholder="Select a plan" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="free">"Free - Basic features"</SelectItem>
                            <SelectItem value="pro">"Pro - Advanced tools"</SelectItem>
                            <SelectItem value="enterprise">"Enterprise - Custom solutions"</SelectItem>
                        </SelectContent>
                    </Select>
                    <FieldDescription>"Choose the plan that best fits your needs."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel html_for="billing-cycle">"Billing Cycle"</FieldLabel>
                    <Select default_value="yearly">
                        <SelectTrigger id="billing-cycle">
                            <SelectValue placeholder="Select billing cycle" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="monthly">"Monthly billing"</SelectItem>
                            <SelectItem value="yearly">"Yearly billing (Save 20%)"</SelectItem>
                        </SelectContent>
                    </Select>
                    <FieldDescription>"Billing cycles can be changed at any time."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}
