use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_TEXT_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Quarterly Report.pdf"</ItemTitle>
                    <ItemDescription>"2.4 MB · Updated 2 hours ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Final"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_SPREADSHEET_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Budget 2025.xlsx"</ItemTitle>
                    <ItemDescription>"856 KB · Updated yesterday"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Draft"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::IMAGE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Hero Banner.png"</ItemTitle>
                    <ItemDescription>"4.1 MB · Updated 3 days ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Review"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
