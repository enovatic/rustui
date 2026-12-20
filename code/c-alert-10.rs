use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert10() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::SHIELD_CHECK_ICON />
            <AlertTitle>"Update your password and enable 2FA."</AlertTitle>
            <AlertAction>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                <Button size=ButtonSize::Xs>"Update"</Button>
            </AlertAction>
        </Alert>
    }
}
