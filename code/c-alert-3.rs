use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert3() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::SHIELD_CHECK_ICON />
            <AlertTitle>"Security Update"</AlertTitle>
            <AlertDescription>"Update your password and enable 2FA."</AlertDescription>
            <AlertAction>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                <Button size=ButtonSize::Xs>"Update"</Button>
            </AlertAction>
        </Alert>
    }
}
