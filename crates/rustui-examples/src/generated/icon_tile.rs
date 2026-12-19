// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/icon-tile (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile attr:aria-hidden="true">
                <Icon icon=lucide::FOLDER_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile variant=IconTileVariant::Elevated attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile variant=IconTileVariant::Frame attr:aria-hidden="true">
                <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Outline attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Frame attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile5() -> impl IntoView {
    view! {
        <div class="flex items-end justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Xs attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Sm attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Default attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Xl attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Outline size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::GLOBE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated class="size-14" attr:aria-hidden="true">
                <Icon icon=lucide::IMAGE_ICON class="size-7" />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="[--icon-tile-icon-size:--spacing(7)] [--icon-tile-size:--spacing(14)]" attr:aria-hidden="true">
                <Icon icon=lucide::SETTINGS2_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <IconTile attr:aria-hidden="true" class="border-primary/10 bg-primary/10 text-primary dark:border-primary/25 dark:bg-primary/15">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-success/15 bg-success/10 text-success-foreground dark:border-success/25 dark:bg-success/15 dark:text-success">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-warning/15 bg-warning/10 text-warning-foreground dark:border-warning/25 dark:bg-warning/15 dark:text-warning">
                <Icon icon=lucide::CLOCK_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-destructive/15 bg-destructive/10 text-destructive-foreground dark:border-destructive/25 dark:bg-destructive/15 dark:text-destructive">
                <Icon icon=lucide::CIRCLE_ALERT_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <IconTile variant=IconTileVariant::Elevated class="text-xs font-medium">"AK"</IconTile>
            <IconTile variant=IconTileVariant::Outline radius=IconTileRadius::Full class="text-muted-foreground text-xs font-medium">
                "12"
            </IconTile>
        </div>
    }
}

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

#[component]
pub fn CIconTile11() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs">
            <FramePanel class="flex flex-col gap-3">
                <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg attr:aria-hidden="true">
                    <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
                </IconTile>
                <div class="flex flex-col gap-1">
                    <h3 class="text-sm font-medium">"Unified dashboard"</h3>
                    <p class="text-muted-foreground text-xs">
                        "Track every project, deployment and metric from a single workspace."
                    </p>
                </div>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CIconTile12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty>
                <EmptyHeader>
                    <EmptyMedia>
                        <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xl attr:aria-hidden="true">
                            <Icon icon=lucide::FOLDER_ICON />
                        </IconTile>
                    </EmptyMedia>
                    <EmptyTitle>"No files yet"</EmptyTitle>
                    <EmptyDescription>
                        "Upload a file to get started. Everything you add shows up here."
                    </EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CIconTile13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile render=As::a().attr("href", "#").attr("aria-label", "Open settings") variant=IconTileVariant::Elevated class="hover:bg-accent focus-visible:ring-ring focus-visible:ring-offset-background transition-colors outline-none focus-visible:ring-2 focus-visible:ring-offset-2">
                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <span class="relative inline-flex" aria-hidden="true">
                <IconTile variant=IconTileVariant::Elevated>
                    <Icon icon=lucide::GLOBE_ICON />
                </IconTile>
                <span class="border-background bg-success absolute -end-0.5 -top-0.5 size-3 rounded-full border-2" />
            </span>
        </div>
    }
}

#[component]
pub fn CIconTile15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Soft class="" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-info-foreground dark:text-info" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-success-foreground dark:text-success" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-warning-foreground dark:text-warning" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-destructive-foreground dark:text-destructive" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Solid class="" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-info text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-success text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-warning text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-destructive text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
        </div>
    }
}

#[component]
pub fn CIconTile17() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated class="bg-indigo-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-amber-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::MESSAGE_SQUARE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-emerald-600 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::SETTINGS2_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-rose-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_ALERT_ICON />
            </IconTile>
        </div>
    }
}
