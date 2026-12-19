// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/icon-stack (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconStack attr:aria-hidden="true">
                <Icon icon=lucide::LAYERS_ICON class="size-4" />
            </IconStack>
        </div>
    }
}

#[component]
pub fn CIconStack2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-8">
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-16 w-14">
                    <Icon icon=lucide::ARCHIVE_ICON class="size-3.5" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Small"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-20 w-18">
                    <Icon icon=lucide::PACKAGE_ICON class="size-4" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Default"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-28 w-24">
                    <Icon icon=lucide::LAYERS_ICON class="size-6" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Large"</span>
            </div>
        </div>
    }
}

#[component]
pub fn CIconStack3() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-7">
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-foreground">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-muted-foreground" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Neutral"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-primary">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-primary" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Primary"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-success">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-success" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Success"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-warning">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-warning" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Warning"</span>
            </div>
        </div>
    }
}

#[component]
pub fn CIconStack4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconStack attr:aria-hidden="true" class="text-primary h-24 w-22">
                <span class="bg-background text-primary flex size-8 items-center justify-center rounded-full border shadow-xs">
                    <Icon icon=lucide::CHECK_ICON class="size-4" />
                </span>
            </IconStack>
        </div>
    }
}

#[component]
pub fn CIconStack5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="max-w-md py-10">
                <EmptyHeader>
                    <EmptyMedia>
                        <IconStack attr:aria-hidden="true" class="text-primary h-24 w-22">
                            <Icon icon=lucide::INBOX_ICON class="text-primary size-5" />
                        </IconStack>
                    </EmptyMedia>
                    <EmptyTitle>"Workspace is ready"</EmptyTitle>
                    <EmptyDescription>
                        "Invite teammates or connect a data source to start filling this view."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent class="flex-row justify-center gap-2">
                    <Button size=ButtonSize::Sm>
                        <Icon icon=lucide::USER_PLUS_ICON attr:data-icon="inline-start" />
                        "Invite team"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                        <Icon icon=lucide::DATABASE_ICON attr:data-icon="inline-start" />
                        "Connect source"
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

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
