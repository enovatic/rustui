use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md items-center justify-center p-4">
            <Item variant=ItemVariant::Outline class="max-w-sm">
                <ItemMedia>
                    <IconStack attr:aria-hidden="true" class="text-primary h-12 w-11">
                        <Icon icon=lucide::PACKAGE_ICON class="text-primary size-3" />
                    </IconStack>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Registry package ready"</ItemTitle>
                    <ItemDescription>
                        "Use IconStack as rich media inside compact shadcn items."
                    </ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}
