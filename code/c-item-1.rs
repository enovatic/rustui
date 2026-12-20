use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CItem1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item>
                <ItemContent>
                    <ItemTitle>"Default Item"</ItemTitle>
                    <ItemDescription>"A simple item with title and description."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>"Outline Item"</ItemTitle>
                    <ItemDescription>"An outlined item with visible border."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant=ItemVariant::Muted>
                <ItemContent>
                    <ItemTitle>"Muted Item"</ItemTitle>
                    <ItemDescription>"A muted item with subtle background."</ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}
