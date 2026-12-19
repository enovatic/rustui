// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/toggle-group (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true spacing=1.0>
                <ToggleGroupItem value="bold" attr:aria-label="Toggle bold">
                    <Icon icon=lucide::BOLD_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="italic" attr:aria-label="Toggle italic">
                    <Icon icon=lucide::ITALIC_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="underline" attr:aria-label="Toggle underline">
                    <Icon icon=lucide::UNDERLINE_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup variant=ToggleVariant::Outline default_value=["all"]>
                <ToggleGroupItem value="all" attr:aria-label="Toggle all">"All"</ToggleGroupItem>
                <ToggleGroupItem value="missed" attr:aria-label="Toggle missed">"Missed"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup3() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <ToggleGroup size=ToggleSize::Sm default_value=["top"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup default_value=["top"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup variant=ToggleVariant::Outline spacing=2.0 default_value=["week"]>
                <ToggleGroupItem value="day">"Day"</ToggleGroupItem>
                <ToggleGroupItem value="week">"Week"</ToggleGroupItem>
                <ToggleGroupItem value="month">"Month"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["active"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="all">"All"</ToggleGroupItem>
                <ToggleGroupItem value="active">"Active"</ToggleGroupItem>
                <ToggleGroupItem value="completed">"Completed"</ToggleGroupItem>
                <ToggleGroupItem value="archived">"Archived"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true orientation=Orientation::Vertical variant=ToggleVariant::Outline spacing=1.0>
                <ToggleGroupItem value="bold" attr:aria-label="Toggle bold">
                    <Icon icon=lucide::BOLD_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="italic" attr:aria-label="Toggle italic">
                    <Icon icon=lucide::ITALIC_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="underline" attr:aria-label="Toggle underline">
                    <Icon icon=lucide::UNDERLINE_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["left"] spacing=1.0>
                <ToggleGroupItem value="left" attr:aria-label="Align left">
                    <Icon icon=lucide::ALIGN_LEFT_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="center" attr:aria-label="Align center">
                    <Icon icon=lucide::ALIGN_CENTER_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="right" attr:aria-label="Align right">
                    <Icon icon=lucide::ALIGN_RIGHT_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="justify" attr:aria-label="Justify">
                    <Icon icon=lucide::MENU_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["list"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="list" attr:aria-label="List view">
                    <Icon icon=lucide::LIST_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="grid" attr:aria-label="Grid view">
                    <Icon icon=lucide::LAYOUT_GRID_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="kanban" attr:aria-label="Kanban view">
                    <Icon icon=lucide::COLUMNS2_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true orientation=Orientation::Vertical spacing=1.0 default_value=["wifi", "bluetooth"]>
                <ToggleGroupItem value="wifi" attr:aria-label="Wi-Fi" class="w-full">
                    <Icon icon=lucide::WIFI_ICON />
                    "Wi-Fi"
                </ToggleGroupItem>
                <ToggleGroupItem value="bluetooth" attr:aria-label="Bluetooth" class="w-full">
                    <Icon icon=lucide::BLUETOOTH_ICON />
                    "Bluetooth"
                </ToggleGroupItem>
                <ToggleGroupItem value="airplane" attr:aria-label="Airplane Mode" class="w-full">
                    <Icon icon=lucide::PLANE_ICON />
                    "Airplane Mode"
                </ToggleGroupItem>
                <ToggleGroupItem value="location" attr:aria-label="Location" class="w-full">
                    <Icon icon=lucide::MAP_PIN_ICON />
                    "Location"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["light"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="light" attr:aria-label="Light theme">
                    <Icon icon=lucide::SUN_ICON />
                    "Light"
                </ToggleGroupItem>
                <ToggleGroupItem value="dark" attr:aria-label="Dark theme">
                    <Icon icon=lucide::MOON_ICON />
                    "Dark"
                </ToggleGroupItem>
                <ToggleGroupItem value="system" attr:aria-label="System theme">
                    <Icon icon=lucide::MONITOR_ICON />
                    "System"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["m"] size=ToggleSize::Sm variant=ToggleVariant::Outline>
                <ToggleGroupItem value="s">"S"</ToggleGroupItem>
                <ToggleGroupItem value="m">"M"</ToggleGroupItem>
                <ToggleGroupItem value="l">"L"</ToggleGroupItem>
                <ToggleGroupItem value="xl">"XL"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["24h"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="1h">"1H"</ToggleGroupItem>
                <ToggleGroupItem value="6h">"6H"</ToggleGroupItem>
                <ToggleGroupItem value="24h">"24H"</ToggleGroupItem>
                <ToggleGroupItem value="7d">"7D"</ToggleGroupItem>
                <ToggleGroupItem value="30d">"30D"</ToggleGroupItem>
                <ToggleGroupItem value="all">"All"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true default_value=["email", "push"] variant=ToggleVariant::Outline spacing=1.0>
                <ToggleGroupItem value="email" attr:aria-label="Email notifications">
                    <Icon icon=lucide::MAIL_ICON />
                    "Email"
                </ToggleGroupItem>
                <ToggleGroupItem value="sms" attr:aria-label="SMS notifications">
                    <Icon icon=lucide::PHONE_ICON />
                    "SMS"
                </ToggleGroupItem>
                <ToggleGroupItem value="push" attr:aria-label="Push notifications">
                    <Icon icon=lucide::BELL_ICON />
                    "Push"
                </ToggleGroupItem>
                <ToggleGroupItem value="slack" attr:aria-label="Slack notifications">
                    <Icon icon=lucide::MESSAGE_SQUARE_ICON />
                    "Slack"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["2"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="1" attr:aria-label="1 column">
                    <Icon icon=lucide::SQUARE_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="2" attr:aria-label="2 columns">
                    <Icon icon=lucide::COLUMNS2_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="3" attr:aria-label="3 columns">
                    <Icon icon=lucide::COLUMNS3_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="4" attr:aria-label="4 columns">
                    <Icon icon=lucide::LAYOUT_GRID_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["asc"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="asc" attr:aria-label="Sort ascending">
                    <Icon icon=lucide::ARROW_UP_ICON />
                    "Ascending"
                </ToggleGroupItem>
                <ToggleGroupItem value="desc" attr:aria-label="Sort descending">
                    <Icon icon=lucide::ARROW_DOWN_ICON />
                    "Descending"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

#[component]
pub fn CToggleGroup16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["monthly"] variant=ToggleVariant::Outline size=ToggleSize::Lg>
                <ToggleGroupItem value="monthly">"Monthly"</ToggleGroupItem>
                <ToggleGroupItem value="yearly" class="gap-2">
                    "Yearly"
                    <span class="bg-primary text-primary-foreground rounded-full px-2 py-0.5 text-xs font-medium">
                        "Save 20%"
                    </span>
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
