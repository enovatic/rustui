use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem11() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::DATABASE_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Database"</ItemTitle>
                        <ItemDescription>"Sync records from your data warehouse"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Connected"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::WEBHOOK_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Webhooks"</ItemTitle>
                        <ItemDescription>"Push realtime events to your endpoints"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Connected"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::CODE_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"API access"</ItemTitle>
                        <ItemDescription>"Build custom integrations with the REST API"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Connect"</Button>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}
