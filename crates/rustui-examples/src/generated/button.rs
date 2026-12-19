// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/button (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;
use std::time::Duration;

#[component]
pub fn CButton1() -> impl IntoView {
    view! {
        <Button>"Default"</Button>
    }
}

#[component]
pub fn CButton2() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
    }
}

#[component]
pub fn CButton3() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>"Outline"</Button>
    }
}

#[component]
pub fn CButton4() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
    }
}

#[component]
pub fn CButton5() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
    }
}

#[component]
pub fn CButton6() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link>"Link"</Button>
    }
}

#[component]
pub fn CButton7() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Xs>"Button"</Button>
    }
}

#[component]
pub fn CButton8() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Sm>"Button"</Button>
    }
}

#[component]
pub fn CButton9() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Lg>"Button"</Button>
    }
}

#[component]
pub fn CButton10() -> impl IntoView {
    view! {
        <Button>"Button"</Button>
    }
}

#[component]
pub fn CButton11() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Icon attr:aria-label="Search">
            <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton12() -> impl IntoView {
    view! {
        <Button>
            "Get Started"
            <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton13() -> impl IntoView {
    view! {
        <Button disabled=true>
            <Spinner attr:aria-hidden="true" />
            "Please wait"
        </Button>
    }
}

#[component]
pub fn CButton14() -> impl IntoView {
    view! {
        <Button>
            <Icon icon=lucide::CLOUD_DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
            "Download"
        </Button>
    }
}

#[component]
pub fn CButton15() -> impl IntoView {
    view! {
        <Button attr:aria-invalid="true">"Invalid State"</Button>
    }
}

#[component]
pub fn CButton16() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>"Github"</Button>
    }
}

#[component]
pub fn CButton17() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>
            "Open Project"
            <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton18() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            "Add Item"
        </Button>
    }
}

#[component]
pub fn CButton19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            "Options"
            <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton20() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>
            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
            "Settings"
        </Button>
    }
}

#[component]
pub fn CButton21() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>
            "Logout"
            <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton22() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>
            <Icon icon=lucide::TRASH2_ICON decorative=false attr:aria-hidden="true" />
            "Delete Account"
        </Button>
    }
}

#[component]
pub fn CButton23() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>
            "Confirm Removal"
            <Icon icon=lucide::CIRCLE_ALERT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton24() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconXs variant=ButtonVariant::Outline attr:aria-label="Close">
            <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton25() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconSm variant=ButtonVariant::Ghost attr:aria-label="Notifications">
            <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton26() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconLg attr:aria-label="Play">
            <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton27() -> impl IntoView {
    view! {
        <Button render=As::a().attr("href", "/")>"Back to Home"</Button>
    }
}

#[component]
pub fn CButton28() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link>
            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
            "Help Center"
        </Button>
    }
}

#[component]
pub fn CButton29() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link class="group/link-button">
            "View Documentation"
            <Icon icon=lucide::ARROW_UP_RIGHT_ICON decorative=false attr:aria-hidden="true" class="transition-transform group-hover/link-button:rotate-45" />
        </Button>
    }
}

#[component]
pub fn CButton30() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Lg>
            <Icon icon=lucide::ZAP_ICON decorative=false attr:aria-hidden="true" />
            "Upgrade Now"
        </Button>
    }
}

#[component]
pub fn CButton31() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Lg>
            "Send Message"
            <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}

#[component]
pub fn CButton32() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-invalid="true">"Invalid Outline"</Button>
    }
}

#[component]
pub fn CButton33() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost attr:aria-invalid="true">"Invalid Ghost"</Button>
    }
}

#[component]
pub fn CButton34() -> impl IntoView {
    view! {
        <Button>
            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
            "Login with Email"
        </Button>
    }
}

#[component]
pub fn CButton35() -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    view! {
        <Button variant=ButtonVariant::Ghost on:click=move |_| is_expanded.set(!is_expanded.get())>
            {move || if is_expanded.get() { "Show less" } else { "Show more" }}
            {move || if is_expanded.get() { view! {
                        <Icon icon=lucide::CHEVRON_UP_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() } else { view! {
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
            }.into_any() }}
        </Button>
    }
}

#[component]
pub fn CButton37() -> impl IntoView {
    view! {
        <Button class="pe-0">
            <Icon icon=lucide::THUMBS_UP_ICON decorative=false attr:aria-hidden="true" />
            "Like"
            <span class="relative ms-1 px-3 text-xs font-medium opacity-80 before:absolute before:inset-0 before:left-0 before:w-px before:bg-[currentColor]/60">
                "456"
            </span>
        </Button>
    }
}

#[component]
pub fn CButton38() -> impl IntoView {
    view! {
        <Button class="pe-0" variant=ButtonVariant::Outline>
            <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
            "Star"
            <span class="text-muted-foreground before:bg-border relative ms-1 px-2 text-xs font-medium before:absolute before:inset-0 before:left-0 before:w-px">
                "589"
            </span>
        </Button>
    }
}

#[component]
pub fn CButton39() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="relative gap-2" attr:aria-label="Inbox (8 unread)">
            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
            "Inbox"
            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm class="absolute -top-1.5 -right-2 rounded-full px-1" attr:aria-hidden="true">
                "8"
            </Badge>
        </Button>
    }
}

#[component]
pub fn CButton40() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label="Search (Command K)">
            <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
            <span>"Search"</span>
            <KbdGroup attr:aria-hidden="true">
                <Kbd>"⌘"</Kbd>
                <Kbd>"K"</Kbd>
            </KbdGroup>
        </Button>
    }
}

#[component]
pub fn CButton41() -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_millis(1500));
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label=move || if clipboard.copied() { "Copied" } else { "Copy" } on:click=move |_| clipboard.copy("https://reui.io")>
            {move || if clipboard.copied() { view! {
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() } else { view! {
                        <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
            }.into_any() }}
            <span>{move || if clipboard.copied() { "Copied" } else { "Copy" }}</span>
        </Button>
    }
}

#[component]
pub fn CButton42() -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_millis(1500));
    view! {
        <Tooltip>
            <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", Signal::derive(move || if clipboard.copied() { "Copied".to_string() } else { "Copy".to_string() })).on_click(move || clipboard.copy("https://reui.io"))>
                {move || if clipboard.copied() { view! {
                            <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() }}
            </TooltipTrigger>
            <TooltipContent>{move || if clipboard.copied() { "Copied" } else { "Copy link" }}</TooltipContent>
        </Tooltip>
    }
}

#[component]
pub fn CButton43() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button size=ButtonSize::Icon variant=ButtonVariant::Outline attr:aria-label=move || if open.get() { "Close menu" } else { "Open menu" } attr:aria-expanded=move || open.get().to_string() on:click=move |_| open.set(!open.get())>
            <span class="relative flex size-4 items-center justify-center">
                <Icon icon=lucide::MENU_ICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("absolute size-4 transition-all duration-200", if open.get() { "scale-75 rotate-90 opacity-0" } else { "scale-100 rotate-0 opacity-100" })) />
                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("absolute size-4 transition-all duration-200", if open.get() { "scale-100 rotate-0 opacity-100" } else { "scale-75 -rotate-90 opacity-0" })) />
            </span>
        </Button>
    }
}

#[component]
pub fn CButton45() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="gap-2" attr:aria-label="Messages (12)">
            "Messages"
            <Badge variant=BadgeVariant::DestructiveOutline size=BadgeSize::Sm attr:aria-hidden="true">
                "12"
            </Badge>
        </Button>
    }
}

#[component]
pub fn CButton46() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="relative pr-8" attr:aria-label="Deploy (ready)">
            "Live"
            <span aria-hidden="true" class="absolute top-1/2 right-3 -translate-y-1/2">
                <span class="relative flex size-2 rounded-full bg-emerald-500 before:absolute before:inset-0 before:animate-ping before:rounded-full before:bg-emerald-400 before:opacity-75 before:duration-1500 after:absolute after:inset-0 after:animate-ping after:rounded-full after:bg-emerald-400 after:opacity-40 after:delay-500 after:duration-1500" />
            </span>
        </Button>
    }
}

#[component]
pub fn CButton47() -> impl IntoView {
    view! {
        <Button attr:aria-label="Updates (new)">
            "Updates"
            <Badge variant=BadgeVariant::Success size=BadgeSize::Xs attr:aria-hidden="true">"New"</Badge>
        </Button>
    }
}

#[component]
pub fn CButton48() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Icon variant=ButtonVariant::Outline class="relative" attr:aria-label="Notifications (8)">
            <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-1 -right-1 rounded-full px-1" attr:aria-hidden="true">
                "8"
            </Badge>
        </Button>
    }
}

#[component]
pub fn CButton49() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link render=As::a().attr("href", "#")>
            <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:data-icon="inline-start" attr:aria-hidden="true" />
            "Go back"
        </Button>
    }
}

#[component]
pub fn CButton50() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link class="group/back-button" render=As::a().attr("href", "#")>
            <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:data-icon="inline-start" attr:aria-hidden="true" class="transition-transform duration-200 group-hover/back-button:-translate-x-1" />
            "Go back"
        </Button>
    }
}

#[component]
pub fn CButton51() -> impl IntoView {
    view! {
        <Button class="group/fab relative flex h-10 w-10 items-center overflow-hidden rounded-full px-3 transition-[width] duration-300 ease-in-out hover:w-32">
            <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 transition-transform duration-300 group-hover/fab:left-3 group-hover/fab:translate-x-0" />
            <span class="ml-8 pr-2 whitespace-nowrap opacity-0 transition-opacity duration-300 group-hover/fab:opacity-100">
                "Create New"
            </span>
        </Button>
    }
}

#[component]
pub fn CButton52() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="group/button h-auto justify-start gap-3 px-4 py-3 text-left">
            <div class="bg-muted text-accent-foreground group-hover/button:bg-background rounded-md flex size-10 items-center justify-center">
                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" class="size-5" />
            </div>
            <div class="flex flex-col gap-0.5">
                <span>"Credit Card"</span>
                <span class="text-muted-foreground text-xs font-normal">
                    "Pay securely with your Visa or Mastercard"
                </span>
            </div>
        </Button>
    }
}

#[component]
pub fn CButton53() -> impl IntoView {
    view! {
        <Button class="group/sliding relative overflow-hidden rounded-full px-6">
            <span class="inline-flex items-center transition-transform duration-300 group-hover/sliding:-translate-x-2">
                "Get Started"
            </span>
            <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" class="absolute right-2.5 translate-x-8 opacity-0 transition-all duration-300 group-hover/sliding:translate-x-0 group-hover/sliding:opacity-100" />
        </Button>
    }
}

#[component]
pub fn CButton54() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Search")>
                <Icon icon=lucide::SEARCH_ICON />
            </TooltipTrigger>
            <TooltipContent class="flex items-center gap-3">
                "Search"
                <Kbd class="-mr-1">"⌘K"</Kbd>
            </TooltipContent>
        </Tooltip>
    }
}

#[component]
pub fn CButton55() -> impl IntoView {
    view! {
        <Button>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CButton56() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CButton57() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Sm>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CButton58() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CButton61() -> impl IntoView {
    let theme = RwSignal::new("light".to_string());
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Icon on:click=move |_| theme.set(if theme.get() == "light" { "dark".to_string() } else { "light".to_string() }) attr:aria-label=move || if theme.get() == "dark" { "Switch to light mode" } else { "Switch to dark mode" }>
            <Icon icon=lucide::SUN_ICON class=Signal::derive(move || cn!("size-4 transition-all duration-300", if theme.get() == "dark" { "scale-0 -rotate-90 opacity-0" } else { "scale-100 rotate-0 opacity-100" })) />
            <Icon icon=lucide::MOON_ICON class=Signal::derive(move || cn!("absolute size-4 transition-all duration-300", if theme.get() == "dark" { "scale-100 rotate-0 opacity-100" } else { "scale-0 rotate-90 opacity-0" })) />
            <span class="sr-only">"Toggle theme"</span>
        </Button>
    }
}
