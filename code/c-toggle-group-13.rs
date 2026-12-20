use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true default_value=["email", "push"] variant=ToggleVariant::Outline spacing=1.0>
                <ToggleGroupItem value="email" attr:aria-label="Email notifications">
                    <Icon icon=lucide::MAIL_ICON />
                    "Email"
                </ToggleGroupItem>
                <ToggleGroupItem value="sms" attr:aria-label="SMS notifications">
                    <Icon icon=lucide::PHONE_ICON />
                    "SMS"
                </ToggleGroupItem>
                <ToggleGroupItem value="push" attr:aria-label="Push notifications">
                    <Icon icon=lucide::BELL_ICON />
                    "Push"
                </ToggleGroupItem>
                <ToggleGroupItem value="slack" attr:aria-label="Slack notifications">
                    <Icon icon=lucide::MESSAGE_SQUARE_ICON />
                    "Slack"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
