use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert4() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Destructive>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Payment Failed"</AlertTitle>
            <AlertDescription>
                <p>"Please check your payment details:"</p>
                <ul class="mt-1 list-inside list-disc space-y-0.5 text-sm">
                    <li>"Card number and expiry"</li>
                    <li>"Billing address"</li>
                    <li>"Available funds"</li>
                </ul>
            </AlertDescription>
        </Alert>
    }
}
