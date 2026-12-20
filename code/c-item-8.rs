use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem8() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-64 flex-col gap-0.5">
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::INBOX_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Inbox"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight class="rounded-full" size=BadgeSize::Xs>
                        "12"
                    </Badge>
                </ItemActions>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SEND_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sent"</ItemTitle>
                </ItemContent>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Drafts"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight class="rounded-full" size=BadgeSize::Xs>
                        "3"
                    </Badge>
                </ItemActions>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::ARCHIVE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Archive"</ItemTitle>
                </ItemContent>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::TRASH2_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Trash"</ItemTitle>
                </ItemContent>
            </Item>
        </div>
    }
}
