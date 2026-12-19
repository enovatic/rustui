// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/sonner (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;
use std::time::Duration;

#[component]
pub fn CSonner1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Event has been created").show(); } variant=ButtonVariant::Outline class="w-fit">
                "Show Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Event has been created").description("Monday, January 3rd at 6:00pm").show(); } variant=ButtonVariant::Outline class="w-fit">
                "Show Toast with Description"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner3() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Left").description("Notification appears in the top left.").position(ToastPosition::TopLeft).show(); }>
                "Top Left"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Center").description("Notification appears in the top center.").position(ToastPosition::TopCenter).show(); }>
                "Top Center"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Right").description("Notification appears in the top right.").position(ToastPosition::TopRight).show(); }>
                "Top Right"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Left").description("Notification appears in the bottom left.").position(ToastPosition::BottomLeft).show(); }>
                "Bottom Left"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Center").description("Notification appears in the bottom center.").position(ToastPosition::BottomCenter).show(); }>
                "Bottom Center"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Right").description("Notification appears in the bottom right.").position(ToastPosition::BottomRight).show(); }>
                "Bottom Right"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner4() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Default notification").show(); }>
                "Default"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::success("Operation completed").classes(ToastClasses { icon: "text-green-500".into(), ..ToastClasses::default() }).show(); }>
                "Success"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::error("Operation failed").classes(ToastClasses { icon: "text-destructive".into(), ..ToastClasses::default() }).show(); }>
                "Error"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::warning("Proceed with caution").classes(ToastClasses { icon: "text-yellow-500".into(), ..ToastClasses::default() }).show(); }>
                "Warning"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::info("System update available").classes(ToastClasses { icon: "text-violet-500".into(), ..ToastClasses::default() }).show(); }>
                "Info"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::loading("Processing...").show(); }>
                "Loading"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner5() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Quick notice").description("Disappears in 2 seconds.").duration(Duration::from_secs(2)).show(); }>
                "2s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Standard notice").description("Disappears in 5 seconds.").duration(Duration::from_secs(5)).show(); }>
                "5s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Extended notice").description("Stays for 10 seconds.").duration(Duration::from_secs(10)).show(); }>
                "10s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="col-span-3 w-full" on:click=move |_| { toast("Persistent notice").description("This toast stays until dismissed.").persistent().close_button(true).show(); }>
                "Persistent"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Message archived").description("The conversation has been moved to archive.").action("Undo", move |_| { toast::success("Action undone").show(); }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Toast with Action"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Confirm deletion").description("This item will be permanently deleted. This action cannot be undone.").action("Delete", move |_| { toast::success("Item deleted").show(); }).cancel("Cancel", move |_| {  }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Confirm Action"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-start gap-3 border p-4 shadow-lg">
                            <Avatar class="size-9 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback>"AJ"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col gap-1">
                                <div class="flex items-center justify-between">
                                    <p class="text-sm font-semibold">"Alex Johnson"</p>
                                    <span class="text-muted-foreground text-xs">"2m ago"</span>
                                </div>
                                <p class="text-muted-foreground text-sm">
                                    "Hey! I've finished the design review. Let me know when you're free to discuss."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=move |_| toast::dismiss()>
                                        "Dismiss"
                                    </Button>
                                    <Button size=ButtonSize::Xs on:click=move |_| toast::dismiss()>
                                        "Reply"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "User Message Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] flex-col gap-2 border p-4 shadow-lg">
                            <div class="flex items-center gap-2">
                                <span class="flex size-2 rounded-full bg-green-500" />
                                <p class="text-sm font-medium">"Deployment Successful"</p>
                            </div>
                            <div class="text-muted-foreground space-y-1 text-xs">
                                <div class="flex items-center justify-between">
                                    <span>"Environment"</span>
                                    <span class="text-foreground font-medium">"Production"</span>
                                </div>
                                <div class="flex items-center justify-between">
                                    <span>"Duration"</span>
                                    <span class="text-foreground font-medium">"42s"</span>
                                </div>
                                <div class="flex items-center justify-between">
                                    <span>"Commit"</span>
                                    <span class="text-foreground font-mono font-medium">"a1b2c3d"</span>
                                </div>
                            </div>
                            <div class="mt-1 flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="flex-1" on:click=move |_| toast::dismiss()>
                                    <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false class="size-3" attr:aria-hidden="true" />
                                    "View Logs"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1" on:click=move |_| toast::dismiss()>
                                    "Open Site"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Deployment Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-start gap-3 border border-l-4 border-l-blue-500 p-4 shadow-lg">
                            <div class="text-blue-500">
                                <Icon icon=lucide::INFO_ICON decorative=false class="size-5 shrink-0" attr:aria-hidden="true" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"New Version Available"</p>
                                <p class="text-muted-foreground text-sm">
                                    "v2.4.0 includes performance improvements and bug fixes."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=move |_| toast::dismiss()>
                                        "Later"
                                    </Button>
                                    <Button size=ButtonSize::Xs on:click=move |_| toast::dismiss()>
                                        "Update Now"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Accent Border Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-green-500 text-white">
                                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"Payment Successful"</p>
                                <p class="text-invert-foreground/70 text-sm">
                                    "Invoice #INV-2025-0042 has been paid. $2,400.00 received."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "View Receipt"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Success Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] flex-col gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex items-start gap-3">
                                <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-red-500 text-white">
                                    <Icon icon=lucide::XICON class="size-3.5" />
                                </div>
                                <div class="flex flex-1 flex-col gap-1">
                                    <p class="text-sm font-semibold">"Build Failed"</p>
                                    <p class="text-invert-foreground/70 text-sm">
                                        "Compilation error in 2 files. Fix errors before deploying."
                                    </p>
                                </div>
                            </div>
                            <Separator class="bg-border/10" />
                            <div class="text-invert-foreground/60 space-y-1 font-mono text-xs">
                                <p>"src/api/auth.ts:42 — TypeError: undefined is not a function"</p>
                                <p>"src/utils/parse.ts:18 — SyntaxError: Unexpected token"</p>
                            </div>
                            <div class="flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground flex-1" on:click=move |_| toast::dismiss()>
                                    "View Logs"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1 border-red-800 bg-red-500 text-white hover:border-red-900 hover:bg-red-600" on:click=move |_| toast::dismiss()>
                                    "Retry Build"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Error Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <Avatar class="border-border/10 size-9 shrink-0 border">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col gap-1">
                                <div class="flex items-center justify-between">
                                    <p class="text-sm font-semibold">"Sarah Chen"</p>
                                    <span class="text-invert-foreground/40 text-xs">"Just now"</span>
                                </div>
                                <p class="text-invert-foreground/70 text-sm">
                                    r#"Invited you to collaborate on "Design System v2""#
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "Decline"
                                    </Button>
                                    <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600" on:click=move |_| toast::dismiss()>
                                        "Accept"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Invite Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-amber-500 text-white">
                                <Icon icon=lucide::ALERT_TRIANGLE_ICON class="size-3.5" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"Session Expiring"</p>
                                <p class="text-invert-foreground/70 text-sm">
                                    "Your session will expire in 5 minutes due to inactivity."
                                </p>
                                <div class="mt-2">
                                    <Button size=ButtonSize::Xs class="border-amber-700 bg-amber-500 text-white hover:border-amber-800 hover:bg-amber-600" on:click=move |_| {
                                            toast::dismiss();
                                            toast::success("Session extended").show();
                                        }>
                                        "Extend Session"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).duration(Duration::from_secs(10)).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Warning Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner17() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] flex-col gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex items-center justify-between">
                                <p class="text-sm font-semibold">"Pull Request #284"</p>
                                <span class="text-invert-foreground/40 text-xs">"2m ago"</span>
                            </div>
                            <p class="text-invert-foreground/70 text-sm">
                                "All reviewers approved. Ready to merge into"
                                {" "}
                                <code class="bg-background/10 rounded px-1 py-0.5 font-mono text-xs">
                                    "main"
                                </code>
                            </p>
                            <Separator class="bg-border/10" />
                            <div class="flex items-center justify-between">
                                <div class="flex -space-x-2">
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    <Avatar class="border-invert size-6 border-2">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback class="text-[10px]">"DK"</AvatarFallback>
                                    </Avatar>
                                </div>
                                <div class="flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "View"
                                    </Button>
                                    <Button size=ButtonSize::Xs class="border-green-800 bg-green-500 text-white hover:border-green-900 hover:bg-green-600" on:click=move |_| {
                                            toast::dismiss();
                                            toast::success("Merged successfully").show();
                                        }>
                                        "Merge"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "PR Merge Toast"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner18() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("File uploaded successfully").description("report-2025.pdf has been saved to your documents.").close_button(true).classes(ToastClasses { close_button: "left-auto! -right-4! -top-1!".into(), ..ToastClasses::default() }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Toast with Close Button"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner19() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Message sent").description("Your message has been delivered.").icon(|| view! {
                        <Icon icon=lucide::SEND_ICON class="size-4" />
                }).show(); }>
                "Send Icon"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Download complete").description("design-assets.zip is ready.").icon(|| view! {
                        <Icon icon=lucide::DOWNLOAD_ICON class="size-4" />
                }).show(); }>
                "Download Icon"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Bookmark added").description("Saved to your collection.").icon(|| view! {
                        <Icon icon=lucide::BOOKMARK_ICON class="size-4" />
                }).show(); }>
                "Bookmark Icon"
            </Button>
        </div>
    }
}

#[component]
pub fn CSonner20() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] flex-col gap-3 border p-4 shadow-lg">
                            <div class="flex items-center gap-3">
                                <div class="rounded-lg flex size-10 shrink-0 items-center justify-center bg-linear-to-br from-violet-500 to-purple-600 text-white shadow-sm">
                                    <Icon icon=lucide::LINK_ICON decorative=false class="size-5" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-1 flex-col gap-0.5">
                                    <p class="text-sm font-semibold">"Integration Connected"</p>
                                    <p class="text-muted-foreground text-xs">"workspace.slack.com"</p>
                                </div>
                                <span class="flex items-center gap-1 text-xs text-green-600">
                                    <span class="size-1.5 rounded-full bg-green-500" />
                                    "Active"
                                </span>
                            </div>
                            <Separator />
                            <div class="text-muted-foreground flex items-center justify-between text-xs">
                                <span>"Syncing 3 channels"</span>
                                <span>"Last sync: just now"</span>
                            </div>
                            <div class="flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="flex-1" on:click=move |_| toast::dismiss()>
                                    <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3" attr:aria-hidden="true" />
                                    "Configure"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1" on:click=move |_| toast::dismiss()>
                                    "Open Dashboard"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Integration Toast"
            </Button>
        </div>
    }
}
