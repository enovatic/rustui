use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CRadioGroup11() -> impl IntoView {
    view! {
        <RadioGroup default_value="payments" class="grid w-full max-w-xs grid-cols-2 gap-4">
            <FieldLabel html_for="payments" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="payments" id="payments" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CIRCLE_DOLLAR_SIGN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Payments"</span>
                            <span class="text-muted-foreground text-xs">
                                "Receive payments from your customers"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="invoices" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="invoices" id="invoices" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Invoices"</span>
                            <span class="text-muted-foreground text-xs">
                                "Create and send invoices to your customers"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="billing" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="billing" id="billing" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Billing"</span>
                            <span class="text-muted-foreground text-xs">
                                "Manage your billing and subscriptions"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="reports" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="reports" id="reports" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CHART_NO_AXES_COLUMN_DECREASING_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Reports"</span>
                            <span class="text-muted-foreground text-xs">
                                "View your reports and analytics"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}
