use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem4() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup class="gap-0">
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::USER_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Profile"</ItemTitle>
                        <ItemDescription>"Manage your account details"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
                <ItemSeparator />
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::SHIELD_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Security"</ItemTitle>
                        <ItemDescription>"Password and two-factor auth"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
                <ItemSeparator />
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::CREDIT_CARD_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Billing"</ItemTitle>
                        <ItemDescription>"Plans, invoices, and payment"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}
