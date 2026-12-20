use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTimeline10() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Timeline default_value=4.0>
                <TimelineItem step=1.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm">"Production Deploy"</TimelineTitle>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"success"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7", "bg-emerald-500 text-white")>
                            <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <div class="text-muted-foreground flex items-center gap-3 text-xs">
                            <span class="font-mono">"a1b2c3d"</span>
                            <span>"·"</span>
                            <span>"main"</span>
                            <span>"·"</span>
                            <span>"42s"</span>
                        </div>
                        <TimelineDate class="mt-1 mb-0">"2 minutes ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=2.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm">"Staging Deploy"</TimelineTitle>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"success"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7", "bg-emerald-500 text-white")>
                            <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <div class="text-muted-foreground flex items-center gap-3 text-xs">
                            <span class="font-mono">"e4f5g6h"</span>
                            <span>"·"</span>
                            <span>"staging"</span>
                            <span>"·"</span>
                            <span>"38s"</span>
                        </div>
                        <TimelineDate class="mt-1 mb-0">"15 minutes ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=3.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm">"Preview Deploy"</TimelineTitle>
                            <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>"failed"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7", "bg-destructive text-white")>
                            <Icon icon=lucide::XICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <div class="text-muted-foreground flex items-center gap-3 text-xs">
                            <span class="font-mono">"i7j8k9l"</span>
                            <span>"·"</span>
                            <span>"feat/auth"</span>
                            <span>"·"</span>
                            <span>"1m 12s"</span>
                        </div>
                        <TimelineDate class="mt-1 mb-0">"1 hour ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=4.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm">"Production Deploy"</TimelineTitle>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"success"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7", "bg-emerald-500 text-white")>
                            <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <div class="text-muted-foreground flex items-center gap-3 text-xs">
                            <span class="font-mono">"m0n1o2p"</span>
                            <span>"·"</span>
                            <span>"main"</span>
                            <span>"·"</span>
                            <span>"45s"</span>
                        </div>
                        <TimelineDate class="mt-1 mb-0">"3 hours ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
            </Timeline>
        </div>
    }
}
