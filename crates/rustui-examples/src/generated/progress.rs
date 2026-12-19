// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/progress (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CProgress1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=56.0>
                <ProgressLabel>"Upload progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}

#[component]
pub fn CProgress2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=30.0 class="**:data-[slot=progress-track]:h-1">
                <ProgressLabel>"Small progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}

#[component]
pub fn CProgress3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=70.0 class="**:data-[slot=progress-track]:h-3">
                <ProgressLabel>"Large progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}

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

#[component]
pub fn CProgress7() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs space-y-4">
            <div class="flex items-center justify-between">
                <span class="text-sm font-medium">"Setup Progress"</span>
                <span class="text-muted-foreground text-xs">
                    "2"
                    {" of "}
                    {"4"}
                    {" steps"}
                </span>
            </div>
            <Progress value=50.0 />
            <div class="flex flex-col gap-2">
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false class="text-success size-4" attr:aria-hidden="true" />
                    <span class="text-foreground">"Account"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false class="text-success size-4" attr:aria-hidden="true" />
                    <span class="text-foreground">"Profile"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                    <span class="text-muted-foreground">"Preferences"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                    <span class="text-muted-foreground">"Review"</span>
                </div>
            </div>
        </div>
    }
}
