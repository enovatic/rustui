use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTimeline6() -> impl IntoView {
    view! {
        <div class="w-full max-w-lg">
            <Timeline default_value=3.0>
                <TimelineItem step=1.0 class="ms-10 pb-10">
                    <TimelineHeader>
                        <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm font-semibold">
                                "Source Code Checkout"
                            </TimelineTitle>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"12s"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("bg-muted text-muted-foreground group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7")>
                            <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent class="mt-2">
                        <Frame stacked=true dense=true spacing=FrameSpacing::Sm>
                            <Collapsible default_open=true class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full">
                                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                                        <div class="flex items-center gap-2">
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                                <AvatarFallback>"A"</AvatarFallback>
                                            </Avatar>
                                            <span class="text-muted-foreground text-xs font-medium">
                                                "Alex Johnson"
                                            </span>
                                        </div>
                                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                                    </FrameHeader>
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <FramePanel>
                                        <p class="text-muted-foreground text-sm leading-relaxed">
                                            "Successfully fetched latest changes from the main branch."
                                        </p>
                                    </FramePanel>
                                </CollapsibleContent>
                            </Collapsible>
                        </Frame>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=2.0 class="ms-10 pb-10">
                    <TimelineHeader>
                        <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm font-semibold">
                                "Dependency Installation"
                            </TimelineTitle>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"1m 45s"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("bg-muted text-muted-foreground group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7")>
                            <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent class="mt-2">
                        <Frame stacked=true dense=true spacing=FrameSpacing::Sm>
                            <Collapsible default_open=true class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full">
                                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                                        <div class="flex items-center gap-2">
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                                <AvatarFallback>"S"</AvatarFallback>
                                            </Avatar>
                                            <span class="text-muted-foreground text-xs font-medium">
                                                "Sarah Chen"
                                            </span>
                                        </div>
                                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                                    </FrameHeader>
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <FramePanel>
                                        <p class="text-muted-foreground text-sm leading-relaxed">
                                            "All npm packages installed and cached for future builds."
                                        </p>
                                    </FramePanel>
                                </CollapsibleContent>
                            </Collapsible>
                        </Frame>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=3.0 class="ms-10 pb-10">
                    <TimelineHeader>
                        <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm font-semibold">
                                "Unit & Integration Tests"
                            </TimelineTitle>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Running"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("bg-muted text-muted-foreground group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7", "ring-primary/20 ring-2")>
                            <Spinner class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent class="mt-2">
                        <Frame stacked=true dense=true spacing=FrameSpacing::Sm>
                            <Collapsible default_open=true class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full">
                                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                                        <div class="flex items-center gap-2">
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                                <AvatarFallback>"M"</AvatarFallback>
                                            </Avatar>
                                            <span class="text-muted-foreground text-xs font-medium">
                                                "Michael Rodriguez"
                                            </span>
                                        </div>
                                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                                    </FrameHeader>
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <FramePanel>
                                        <p class="text-muted-foreground text-sm leading-relaxed">
                                            "Running 142 test suites across the entire codebase..."
                                        </p>
                                    </FramePanel>
                                </CollapsibleContent>
                            </Collapsible>
                        </Frame>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=4.0 class="ms-10 pb-10">
                    <TimelineHeader>
                        <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <div class="flex items-center gap-2">
                            <TimelineTitle class="text-sm font-semibold">"Production Build"</TimelineTitle>
                            <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Pending"</Badge>
                        </div>
                        <TimelineIndicator class=cn!("bg-muted text-muted-foreground group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7")>
                            <Icon icon=lucide::CIRCLE_ICON class="size-3.5" />
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent class="mt-2">
                        <Frame stacked=true dense=true spacing=FrameSpacing::Sm>
                            <Collapsible default_open=true class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full">
                                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                                        <div class="flex items-center gap-2">
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                                <AvatarFallback>"E"</AvatarFallback>
                                            </Avatar>
                                            <span class="text-muted-foreground text-xs font-medium">
                                                "Emma Wilson"
                                            </span>
                                        </div>
                                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                                    </FrameHeader>
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <FramePanel>
                                        <p class="text-muted-foreground text-sm leading-relaxed">
                                            "Optimizing assets and generating static site pages."
                                        </p>
                                    </FramePanel>
                                </CollapsibleContent>
                            </Collapsible>
                        </Frame>
                    </TimelineContent>
                </TimelineItem>
            </Timeline>
        </div>
    }
}
