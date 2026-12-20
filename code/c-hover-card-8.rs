use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CHoverCard8() -> impl IntoView {
    let current = RwSignal::new(0);
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=200.0 class="text-primary cursor-default text-sm font-medium underline decoration-dashed decoration-1 underline-offset-4">
                    "What's new?"
                </HoverCardTrigger>
                <HoverCardContent class="w-72 space-y-1 px-3 pt-3 pb-2">
                    <div class="flex items-center justify-between">
                        <div class="flex items-center gap-2">
                            <span class="font-semibold">
                                {move || if current.get() == 0 { "v3.2.0" } else if current.get() == 1 { "v3.1.4" } else if current.get() == 2 { "v3.1.0" } else { "v3.0.0" }}
                            </span>
                            <Badge variant=Signal::derive(move || if current.get() == 0 { BadgeVariant::Success } else if current.get() == 1 { BadgeVariant::Destructive } else if current.get() == 2 { BadgeVariant::Info } else { BadgeVariant::Warning }) size=BadgeSize::Xs>
                                {move || if current.get() == 0 { "Latest" } else if current.get() == 1 { "Patch" } else if current.get() == 2 { "Minor" } else { "Major" }}
                            </Badge>
                        </div>
                        <span class="text-muted-foreground">
                            {move || if current.get() == 0 { "Feb 5, 2026" } else if current.get() == 1 { "Jan 22, 2026" } else if current.get() == 2 { "Jan 10, 2026" } else { "Dec 15, 2025" }}
                        </span>
                    </div>
                    <p class="text-muted-foreground leading-relaxed">
                        {move || if current.get() == 0 { "Added real-time collaboration cursors, improved markdown editor performance, and fixed PDF export layout issues." } else if current.get() == 1 { "Resolved a memory leak in the dashboard widgets, patched a security vulnerability in file uploads." } else if current.get() == 2 { "Introduced API rate limiting dashboard, added webhook retry configuration, and new audit log filters." } else { "Complete UI redesign with new component library, migrated to edge runtime, and added multi-tenant workspace support." }}
                    </p>
                    <div class="flex items-center justify-between">
                        <div class="flex gap-1">
                            <span class=move || if current.get() == 0 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 1 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 2 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 3 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                        </div>
                        <div class="flex gap-0.5">
                            <Button attr:aria-label="Previous release" class="size-6" disabled=Signal::derive(move || current.get() == 0) on:click=move |_| { if current.get() > 0 { current.set(current.get() - 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                            <Button attr:aria-label="Next release" class="size-6" disabled=Signal::derive(move || current.get() == 3) on:click=move |_| { if current.get() < 3 { current.set(current.get() + 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
