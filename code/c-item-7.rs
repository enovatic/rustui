use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem7() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-64 flex-col gap-0.5">
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SEARCH_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Search"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘K"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::PLUS_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"New File"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘N"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SAVE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Save"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘S"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SETTINGS_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Settings"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘,"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::LOG_OUT_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sign Out"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘Q"</Kbd>
                </ItemActions>
            </Item>
        </div>
    }
}
