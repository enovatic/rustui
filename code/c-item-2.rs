use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::MAIL_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Email Notifications"</ItemTitle>
                    <ItemDescription>"Receive updates via email"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Configure"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::BELL_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Push Notifications"</ItemTitle>
                    <ItemDescription>"Get notified on your device"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=ButtonSize::Sm>"Enable"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
