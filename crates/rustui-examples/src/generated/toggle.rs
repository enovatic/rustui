// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/toggle (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle1() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Toggle bold" default_pressed=true>
                <Icon icon=lucide::BOLD_ICON />
            </Toggle>
            <Toggle attr:aria-label="Toggle italic">
                <Icon icon=lucide::ITALIC_ICON />
            </Toggle>
            <Toggle attr:aria-label="Toggle underline">
                <Icon icon=lucide::UNDERLINE_ICON />
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle italic">
                <Icon icon=lucide::ITALIC_ICON />
                "Italic"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bold">
                <Icon icon=lucide::BOLD_ICON />
                "Bold"
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle3() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Small toggle">
                "Small"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Default attr:aria-label="Default toggle">
                "Default"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Lg attr:aria-label="Large toggle">
                "Large"
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle4() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <div class="flex items-center gap-2">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Button"</Button>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Small toggle">
                    "Toggle"
                </Toggle>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                    <Icon icon=lucide::BOLD_ICON />
                </Button>
                <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bold icon">
                    <Icon icon=lucide::BOLD_ICON />
                </Toggle>
            </div>
        </div>
    }
}

#[component]
pub fn CToggle5() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Disabled toggle" disabled=true>"Disabled"</Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Disabled outline toggle" disabled=true>
                "Disabled"
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bookmark">
                <Icon icon=lucide::BOOKMARK_ICON class="group-aria-pressed/toggle:fill-accent-foreground" />
                "Bookmark"
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle7() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle attr:aria-label="Toggle notifications" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                <div class="relative">
                    <Icon icon=lucide::BELL_ICON />
                    {move || (!pressed.get()).then(|| view! {
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-2 -right-2 rounded-full!">
                                "3"
                            </Badge>
                    })}
                </div>
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle8() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Small"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Toggle star small">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Default"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Default attr:aria-label="Toggle star default">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Large"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Lg attr:aria-label="Toggle star large">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
        </div>
    }
}

#[component]
pub fn CToggle9() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle attr:aria-label="Toggle favorite" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                {move || if pressed.get() { view! {
                            <Icon icon=lucide::HEART_ICON class="fill-current" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::HEART_ICON />
                }.into_any() }}
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle10() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bookmark" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                {move || if pressed.get() { view! {
                            <Icon icon=lucide::BOOKMARK_CHECK_ICON class="fill-current" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::BOOKMARK_ICON />
                }.into_any() }}
                {move || if pressed.get() { "Bookmarked" } else { "Bookmark" }}
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle11() -> impl IntoView {
    let liked = RwSignal::new(false);
    let retweeted = RwSignal::new(false);
    let shared = RwSignal::new(false);
    let bookmarked = RwSignal::new(false);
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Like" pressed=liked on_pressed_change=move |next| liked.set(next)>
                <Icon icon=lucide::HEART_ICON />
                {move || if liked.get() { "13" } else { "12" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Retweet" pressed=retweeted on_pressed_change=move |next| retweeted.set(next)>
                <Icon icon=lucide::REPEAT2_ICON />
                {move || if retweeted.get() { "6" } else { "5" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Share" pressed=shared on_pressed_change=move |next| shared.set(next)>
                <Icon icon=lucide::SHARE2_ICON />
                {move || if shared.get() { "4" } else { "3" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Bookmark" pressed=bookmarked on_pressed_change=move |next| bookmarked.set(next)>
                <Icon icon=lucide::BOOKMARK_ICON />
                {move || if bookmarked.get() { "9" } else { "8" }}
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=toggle_as(ToggleVariant::Outline, ToggleSize::Default).attr("aria-label", "Pin to sidebar")>
                    <Icon icon=lucide::PIN_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"Pin to sidebar"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CToggle13() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Enabled default">
                <Icon icon=lucide::BOLD_ICON />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Enabled outline">
                <Icon icon=lucide::ITALIC_ICON />
            </Toggle>
            <Toggle disabled=true attr:aria-label="Disabled default">
                <Icon icon=lucide::UNDERLINE_ICON />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline disabled=true attr:aria-label="Disabled outline">
                <Icon icon=lucide::STRIKETHROUGH_ICON />
            </Toggle>
        </div>
    }
}

#[component]
pub fn CToggle14() -> impl IntoView {
    let muted = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle size=ToggleSize::Lg variant=ToggleVariant::Outline attr:aria-label="Toggle mute" pressed=muted on_pressed_change=move |next| muted.set(next)>
                {move || if muted.get() { view! {
                            <Icon icon=lucide::VOLUME_OFF_ICON />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::VOLUME2_ICON />
                }.into_any() }}
                {move || if muted.get() { "Muted" } else { "Sound" }}
            </Toggle>
        </div>
    }
}
