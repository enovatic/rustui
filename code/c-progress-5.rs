use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CProgress5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col">
            <ItemGroup>
                <Item size=ItemSize::Xs class="px-0">
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::FILE_ICON class="text-muted-foreground size-4" />
                    </ItemMedia>
                    <ItemContent class="flex-1 truncate">
                        <ItemTitle class="cursor-pointer truncate hover:underline">"document.pdf"</ItemTitle>
                    </ItemContent>
                    <ItemContent class="w-32">
                        <Progress value=45.0 class="**:data-[slot=progress-track]:h-1" />
                    </ItemContent>
                    <ItemActions class="w-20 justify-end">
                        <span class="text-foreground">"2m 30s"</span>
                    </ItemActions>
                </Item>
                <Item size=ItemSize::Xs class="px-0">
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::FILE_ICON class="text-muted-foreground size-4" />
                    </ItemMedia>
                    <ItemContent class="flex-1 truncate">
                        <ItemTitle class="cursor-pointer truncate hover:underline">
                            "presentation.pptx"
                        </ItemTitle>
                    </ItemContent>
                    <ItemContent class="w-32">
                        <Progress value=78.0 class="**:data-[slot=progress-track]:h-1" />
                    </ItemContent>
                    <ItemActions class="w-20 justify-end">
                        <span class="text-foreground">"45s"</span>
                    </ItemActions>
                </Item>
                <Item size=ItemSize::Xs class="px-0">
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::FILE_ICON class="text-muted-foreground size-4" />
                    </ItemMedia>
                    <ItemContent class="flex-1 truncate">
                        <ItemTitle class="cursor-pointer truncate hover:underline">
                            "spreadsheet.xlsx"
                        </ItemTitle>
                    </ItemContent>
                    <ItemContent class="w-32">
                        <Progress value=12.0 class="**:data-[slot=progress-track]:h-1" />
                    </ItemContent>
                    <ItemActions class="w-20 justify-end">
                        <span class="text-foreground">"5m 12s"</span>
                    </ItemActions>
                </Item>
                <Item size=ItemSize::Xs class="px-0">
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::FILE_ICON class="text-muted-foreground size-4" />
                    </ItemMedia>
                    <ItemContent class="flex-1 truncate">
                        <ItemTitle class="cursor-pointer truncate hover:underline">"image.jpg"</ItemTitle>
                    </ItemContent>
                    <ItemContent class="w-32">
                        <Progress value=100.0 class="**:data-[slot=progress-track]:h-1" />
                    </ItemContent>
                    <ItemActions class="w-20 justify-end">
                        <span class="text-foreground">"Complete"</span>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}
