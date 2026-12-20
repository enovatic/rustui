use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile10() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center justify-center">
            <Item variant=ItemVariant::Outline>
                <ItemMedia>
                    <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Sm attr:aria-hidden="true">
                        <Icon icon=lucide::FILE_TEXT_ICON />
                    </IconTile>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Quarterly report"</ItemTitle>
                    <ItemDescription>"Updated 2 hours ago by Anna"</ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}
