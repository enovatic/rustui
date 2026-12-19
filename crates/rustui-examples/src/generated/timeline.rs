// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/timeline (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTimeline1() -> impl IntoView {
    view! {
        <Timeline default_value=2.0 class="w-full max-w-md">
            <TimelineItem step=1.0>
                <TimelineHeader>
                    <TimelineDate>"March 2024"</TimelineDate>
                    <TimelineTitle>"Project Initialized"</TimelineTitle>
                </TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineContent>
                    "Successfully set up the project repository and initial architecture."
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0>
                <TimelineHeader>
                    <TimelineDate>"April 2024"</TimelineDate>
                    <TimelineTitle>"Beta Release"</TimelineTitle>
                </TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineContent>"Launched the beta version for early testers and feedback."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0>
                <TimelineHeader>
                    <TimelineDate>"June 2024"</TimelineDate>
                    <TimelineTitle>"Official Launch"</TimelineTitle>
                </TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineContent>"The platform is now live for all users worldwide."</TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

#[component]
pub fn CTimeline2() -> impl IntoView {
    view! {
        <Timeline default_value=2.0 class="w-full max-w-md">
            <TimelineItem step=1.0 class="sm:group-data-[orientation=vertical]/timeline:ms-32">
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate class="sm:group-data-[orientation=vertical]/timeline:absolute sm:group-data-[orientation=vertical]/timeline:-left-32 sm:group-data-[orientation=vertical]/timeline:w-20 sm:group-data-[orientation=vertical]/timeline:text-right">
                        "Jan 2025"
                    </TimelineDate>
                    <TimelineTitle class="sm:-mt-0.5">"AI Engine Integration"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>
                    "Deep integration of advanced LLMs for real-time code generation and context-aware suggestions."
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0 class="sm:group-data-[orientation=vertical]/timeline:ms-32">
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate class="sm:group-data-[orientation=vertical]/timeline:absolute sm:group-data-[orientation=vertical]/timeline:-left-32 sm:group-data-[orientation=vertical]/timeline:w-20 sm:group-data-[orientation=vertical]/timeline:text-right">
                        "Feb 2025"
                    </TimelineDate>
                    <TimelineTitle class="sm:-mt-0.5">"Collaborative Editing"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>
                    "Multi-user real-time collaboration with shared cursors and instant synchronization across workspaces."
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0 class="sm:group-data-[orientation=vertical]/timeline:ms-32">
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate class="sm:group-data-[orientation=vertical]/timeline:absolute sm:group-data-[orientation=vertical]/timeline:-left-32 sm:group-data-[orientation=vertical]/timeline:w-20 sm:group-data-[orientation=vertical]/timeline:text-right">
                        "Mar 2025"
                    </TimelineDate>
                    <TimelineTitle class="sm:-mt-0.5">"Visual Theme Builder"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>
                    "Interactive interface for creating and managing custom design systems with automated CSS variable generation."
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=4.0 class="sm:group-data-[orientation=vertical]/timeline:ms-32">
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate class="sm:group-data-[orientation=vertical]/timeline:absolute sm:group-data-[orientation=vertical]/timeline:-left-32 sm:group-data-[orientation=vertical]/timeline:w-20 sm:group-data-[orientation=vertical]/timeline:text-right">
                        "Apr 2025"
                    </TimelineDate>
                    <TimelineTitle class="sm:-mt-0.5">"Enterprise Security"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>
                    "Role-based access control, SOC2 compliance audit, and enhanced data encryption protocols."
                </TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

#[component]
pub fn CTimeline3() -> impl IntoView {
    view! {
        <Timeline default_value=3.0 class="w-full max-w-md">
            <TimelineItem step=1.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineDate>"Mar 15, 2024"</TimelineDate>
                    <TimelineTitle>"Order Placed"</TimelineTitle>
                    <TimelineIndicator class="group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center group-data-completed/timeline-item:border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::CHECK_ICON class="size-4 group-not-data-completed/timeline-item:hidden" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>"Your order has been received and is being processed."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineDate>"Mar 16, 2024"</TimelineDate>
                    <TimelineTitle>"Payment Confirmed"</TimelineTitle>
                    <TimelineIndicator class="group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center group-data-completed/timeline-item:border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::CHECK_ICON class="size-4 group-not-data-completed/timeline-item:hidden" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>"Transaction successful. Preparing for shipment."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineDate>"Mar 18, 2024"</TimelineDate>
                    <TimelineTitle>"Shipped"</TimelineTitle>
                    <TimelineIndicator class="group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center group-data-completed/timeline-item:border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::CHECK_ICON class="size-4 group-not-data-completed/timeline-item:hidden" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>"Your package is on its way. Track your delivery."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=4.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineDate>"Mar 20, 2024"</TimelineDate>
                    <TimelineTitle>"Delivered"</TimelineTitle>
                    <TimelineIndicator class="group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center group-data-completed/timeline-item:border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::CHECK_ICON class="size-4 group-not-data-completed/timeline-item:hidden" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>"Package successfully delivered to the recipient."</TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

#[component]
pub fn CTimeline4() -> impl IntoView {
    view! {
        <Timeline default_value=3.0 class="w-full max-w-md">
            <TimelineItem step=1.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineTitle class="mt-0.5">"Forked Repository"</TimelineTitle>
                    <TimelineIndicator class="bg-primary/10 group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::GIT_FORK_ICON class="size-4" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>
                    "Forked the repository to create a new branch for development."
                    <TimelineDate class="mt-2 mb-0">"15 minutes ago"</TimelineDate>
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineTitle class="mt-0.5">"Pull Request Submitted"</TimelineTitle>
                    <TimelineIndicator class="bg-primary/10 group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::GIT_PULL_REQUEST_ARROW_ICON class="size-3.5" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>
                    "Submitted PR #342 with new feature implementation. Waiting for code review."
                    <TimelineDate class="mt-2 mb-0">"10 minutes ago"</TimelineDate>
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineTitle class="mt-0.5">"Comparing Branches"</TimelineTitle>
                    <TimelineIndicator class="bg-primary/10 group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::GIT_COMPARE_ARROWS_ICON class="size-3.5" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>
                    "Received comments on PR. Minor adjustments needed in error handling."
                    <TimelineDate class="mt-2 mb-0">"5 minutes ago"</TimelineDate>
                </TimelineContent>
            </TimelineItem>
            <TimelineItem step=4.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                    <TimelineTitle class="mt-0.5">"Merged Branch"</TimelineTitle>
                    <TimelineIndicator class="bg-primary/10 group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7">
                        <Icon icon=lucide::GIT_MERGE_ICON class="size-3.5" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent>
                    "Merged the feature branch into the main branch. Ready for deployment."
                    <TimelineDate class="mt-2 mb-0">"Just now"</TimelineDate>
                </TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

#[component]
pub fn CTimeline5() -> impl IntoView {
    view! {
        <Timeline default_value=3.0 class="w-full max-w-md">
            <TimelineItem step=1.0 class=cn!("w-[calc(50%-1.5rem)] odd:ms-auto even:me-auto even:text-right even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:-right-6 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:left-auto", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:translate-x-1/2 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:-right-6", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:left-auto even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:translate-x-1/2")>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Jan 2024"</TimelineDate>
                    <TimelineTitle>"Seed Funding"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
            </TimelineItem>
            <TimelineItem step=2.0 class=cn!("w-[calc(50%-1.5rem)] odd:ms-auto even:me-auto even:text-right even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:-right-6 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:left-auto", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:translate-x-1/2 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:-right-6", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:left-auto even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:translate-x-1/2")>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Mar 2024"</TimelineDate>
                    <TimelineTitle>"Product MVP"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
            </TimelineItem>
            <TimelineItem step=3.0 class=cn!("w-[calc(50%-1.5rem)] odd:ms-auto even:me-auto even:text-right even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:-right-6 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:left-auto", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:translate-x-1/2 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:-right-6", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:left-auto even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:translate-x-1/2")>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"May 2024"</TimelineDate>
                    <TimelineTitle>"First Client"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
            </TimelineItem>
            <TimelineItem step=4.0 class=cn!("w-[calc(50%-1.5rem)] odd:ms-auto even:me-auto even:text-right even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:-right-6 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:left-auto", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:translate-x-1/2 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:-right-6", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:left-auto even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:translate-x-1/2")>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Jul 2024"</TimelineDate>
                    <TimelineTitle>"Series A"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
            </TimelineItem>
            <TimelineItem step=5.0 class=cn!("w-[calc(50%-1.5rem)] odd:ms-auto even:me-auto even:text-right even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:-right-6 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:left-auto", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-indicator]:translate-x-1/2 even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:-right-6", "even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:left-auto even:group-data-[orientation=vertical]/timeline:**:data-[slot=timeline-separator]:translate-x-1/2")>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Sep 2024"</TimelineDate>
                    <TimelineTitle>"Global Expansion"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
            </TimelineItem>
        </Timeline>
    }
}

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

#[component]
pub fn CTimeline7() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Timeline default_value=0.0 class="gap-2.5">
                <TimelineItem step=1.0 class="has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-foreground/20 group-data-[orientation=vertical]/timeline:not-last:pb-0">
                    <TimelineHeader class="flex items-center gap-2.5">
                        <TimelineSeparator class="" />
                        <TimelineIndicator class=cn!("size-2 border-none", "bg-emerald-500") />
                        <TimelineDate class="text-muted-foreground/60 mb-0 text-[10px] font-semibold uppercase">
                            "Dec 15, 2025"
                        </TimelineDate>
                    </TimelineHeader>
                    <TimelineContent class="text-foreground text-sm font-medium">
                        <span class="text-muted-foreground">"Completed"</span>
                        " Beta Program"
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=2.0 class="has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-foreground/20 group-data-[orientation=vertical]/timeline:not-last:pb-0">
                    <TimelineHeader class="flex items-center gap-2.5">
                        <TimelineSeparator class="" />
                        <TimelineIndicator class=cn!("size-2 border-none", "bg-violet-500") />
                        <TimelineDate class="text-muted-foreground/60 mb-0 text-[10px] font-semibold uppercase">
                            "Nov 01, 2025"
                        </TimelineDate>
                    </TimelineHeader>
                    <TimelineContent class="text-foreground text-sm font-medium">
                        <span class="text-muted-foreground">"Completed"</span>
                        " Usability Testing"
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=3.0 class="has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-foreground/20 group-data-[orientation=vertical]/timeline:not-last:pb-0">
                    <TimelineHeader class="flex items-center gap-2.5">
                        <TimelineSeparator class="" />
                        <TimelineIndicator class=cn!("size-2 border-none", "bg-fuchsia-500") />
                        <TimelineDate class="text-muted-foreground/60 mb-0 text-[10px] font-semibold uppercase">
                            "Oct 15, 2025"
                        </TimelineDate>
                    </TimelineHeader>
                    <TimelineContent class="text-foreground text-sm font-medium">
                        <span class="text-muted-foreground">"Initiated"</span>
                        " Design Phase"
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=4.0 class="has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-foreground/20 group-data-[orientation=vertical]/timeline:not-last:pb-0">
                    <TimelineHeader class="flex items-center gap-2.5">
                        <TimelineSeparator class="" />
                        <TimelineIndicator class=cn!("size-2 border-none", "bg-blue-500") />
                        <TimelineDate class="text-muted-foreground/60 mb-0 text-[10px] font-semibold uppercase">
                            "Aug 01, 2024"
                        </TimelineDate>
                    </TimelineHeader>
                    <TimelineContent class="text-foreground text-sm font-medium">
                        <span class="text-muted-foreground">"Completed"</span>
                        " Requirements Gathering"
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=5.0 class="has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-foreground/20 group-data-[orientation=vertical]/timeline:not-last:pb-0">
                    <TimelineHeader class="flex items-center gap-2.5">
                        <TimelineSeparator class="" />
                        <TimelineIndicator class=cn!("size-2 border-none", "bg-red-500") />
                        <TimelineDate class="text-muted-foreground/60 mb-0 text-[10px] font-semibold uppercase">
                            "Jul 15, 2024"
                        </TimelineDate>
                    </TimelineHeader>
                    <TimelineContent class="text-foreground text-sm font-medium">
                        <span class="text-muted-foreground">"Started"</span>
                        " Project Kickoff"
                    </TimelineContent>
                </TimelineItem>
            </Timeline>
        </div>
    }
}

#[component]
pub fn CTimeline8() -> impl IntoView {
    view! {
        <Timeline default_value=2.0 orientation=Orientation::Horizontal class="w-full max-w-xl">
            <TimelineItem step=1.0>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Week 1"</TimelineDate>
                    <TimelineTitle>"Planning"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>"Scope definition and resource planning."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Week 2"</TimelineDate>
                    <TimelineTitle>"Design"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>"UI/UX design and prototyping."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0>
                <TimelineHeader>
                    <TimelineSeparator />
                    <TimelineDate>"Week 4"</TimelineDate>
                    <TimelineTitle>"Development"</TimelineTitle>
                    <TimelineIndicator />
                </TimelineHeader>
                <TimelineContent>"Core features implementation."</TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

#[component]
pub fn CTimeline9() -> impl IntoView {
    view! {
        <Timeline default_value=2.0 orientation=Orientation::Horizontal class="w-full max-w-xl">
            <TimelineItem step=1.0 class="group-data-[orientation=horizontal]/timeline:mt-0">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=horizontal]/timeline:top-8" />
                    <TimelineDate class="mb-10">"Oct 2024"</TimelineDate>
                    <TimelineTitle>"Kickoff"</TimelineTitle>
                    <TimelineIndicator class="group-data-[orientation=horizontal]/timeline:top-8" />
                </TimelineHeader>
                <TimelineContent>"Defining project goals and core team selection."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0 class="group-data-[orientation=horizontal]/timeline:mt-0">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=horizontal]/timeline:top-8" />
                    <TimelineDate class="mb-10">"Nov 2024"</TimelineDate>
                    <TimelineTitle>"Discovery"</TimelineTitle>
                    <TimelineIndicator class="group-data-[orientation=horizontal]/timeline:top-8" />
                </TimelineHeader>
                <TimelineContent>"User research and requirements gathering phase."</TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0 class="group-data-[orientation=horizontal]/timeline:mt-0">
                <TimelineHeader>
                    <TimelineSeparator class="group-data-[orientation=horizontal]/timeline:top-8" />
                    <TimelineDate class="mb-10">"Dec 2024"</TimelineDate>
                    <TimelineTitle>"Implementation"</TimelineTitle>
                    <TimelineIndicator class="group-data-[orientation=horizontal]/timeline:top-8" />
                </TimelineHeader>
                <TimelineContent>"Core development and sprint execution."</TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}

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

#[component]
pub fn CTimeline11() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <Timeline default_value=5.0>
                <TimelineItem step=1.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:top-2 group-data-[orientation=vertical]/timeline:-left-8 group-data-[orientation=vertical]/timeline:h-[calc(100%-2.5rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <TimelineIndicator class="size-8 overflow-hidden rounded-full border-none group-data-[orientation=vertical]/timeline:-left-8">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                            </Avatar>
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <p class="text-sm">
                            <span class="font-medium">"Alex Johnson"</span>
                            " "
                            <span class="text-muted-foreground">"pushed 3 commits to"</span>
                            " "
                            <span class="font-medium">"main"</span>
                        </p>
                        <TimelineDate class="mt-0.5 mb-0">"5 minutes ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=2.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:top-2 group-data-[orientation=vertical]/timeline:-left-8 group-data-[orientation=vertical]/timeline:h-[calc(100%-2.5rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <TimelineIndicator class="size-8 overflow-hidden rounded-full border-none group-data-[orientation=vertical]/timeline:-left-8">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                            </Avatar>
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <p class="text-sm">
                            <span class="font-medium">"Sarah Chen"</span>
                            " "
                            <span class="text-muted-foreground">"opened pull request"</span>
                            " "
                            <span class="font-medium">"#284 — Add dark mode"</span>
                        </p>
                        <TimelineDate class="mt-0.5 mb-0">"20 minutes ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=3.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:top-2 group-data-[orientation=vertical]/timeline:-left-8 group-data-[orientation=vertical]/timeline:h-[calc(100%-2.5rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <TimelineIndicator class="size-8 overflow-hidden rounded-full border-none group-data-[orientation=vertical]/timeline:-left-8">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                <AvatarFallback class="text-[10px]">"DK"</AvatarFallback>
                            </Avatar>
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <p class="text-sm">
                            <span class="font-medium">"David Kim"</span>
                            " "
                            <span class="text-muted-foreground">"commented on"</span>
                            " "
                            <span class="font-medium">"Issue #142"</span>
                        </p>
                        <TimelineDate class="mt-0.5 mb-0">"1 hour ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=4.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:top-2 group-data-[orientation=vertical]/timeline:-left-8 group-data-[orientation=vertical]/timeline:h-[calc(100%-2.5rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <TimelineIndicator class="size-8 overflow-hidden rounded-full border-none group-data-[orientation=vertical]/timeline:-left-8">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                <AvatarFallback class="text-[10px]">"EW"</AvatarFallback>
                            </Avatar>
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <p class="text-sm">
                            <span class="font-medium">"Emma Wilson"</span>
                            " "
                            <span class="text-muted-foreground">"deployed to"</span>
                            " "
                            <span class="font-medium">"production"</span>
                        </p>
                        <TimelineDate class="mt-0.5 mb-0">"2 hours ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
                <TimelineItem step=5.0 class="group-data-[orientation=vertical]/timeline:ms-10">
                    <TimelineHeader>
                        <TimelineSeparator class="bg-input! group-data-[orientation=vertical]/timeline:top-2 group-data-[orientation=vertical]/timeline:-left-8 group-data-[orientation=vertical]/timeline:h-[calc(100%-2.5rem)] group-data-[orientation=vertical]/timeline:translate-y-7" />
                        <TimelineIndicator class="size-8 overflow-hidden rounded-full border-none group-data-[orientation=vertical]/timeline:-left-8">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                <AvatarFallback class="text-[10px]">"MR"</AvatarFallback>
                            </Avatar>
                        </TimelineIndicator>
                    </TimelineHeader>
                    <TimelineContent>
                        <p class="text-sm">
                            <span class="font-medium">"Michael Rodriguez"</span>
                            " "
                            <span class="text-muted-foreground">"merged branch"</span>
                            " "
                            <span class="font-medium">"feat/notifications"</span>
                        </p>
                        <TimelineDate class="mt-0.5 mb-0">"3 hours ago"</TimelineDate>
                    </TimelineContent>
                </TimelineItem>
            </Timeline>
        </div>
    }
}

#[component]
pub fn CTimeline12() -> impl IntoView {
    view! {
        <Timeline default_value=3.0 orientation=Orientation::Horizontal class="w-full max-w-xl">
            <TimelineItem step=1.0>
                <TimelineHeader>
                    <TimelineSeparator class="bg-input! group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:left-2.5 group-data-[orientation=horizontal]/timeline:w-[calc(100%-2.25rem)]" />
                    <TimelineDate>"Jan 2025"</TimelineDate>
                    <TimelineTitle class="flex items-center gap-2">"v1.0"</TimelineTitle>
                    <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none", "bg-emerald-500 text-white")>
                        <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent class="text-xs">"Initial Release"</TimelineContent>
            </TimelineItem>
            <TimelineItem step=2.0>
                <TimelineHeader>
                    <TimelineSeparator class="bg-input! group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:left-2.5 group-data-[orientation=horizontal]/timeline:w-[calc(100%-2.25rem)]" />
                    <TimelineDate>"Mar 2025"</TimelineDate>
                    <TimelineTitle class="flex items-center gap-2">"v1.1"</TimelineTitle>
                    <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none", "bg-emerald-500 text-white")>
                        <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent class="text-xs">"Bug Fixes"</TimelineContent>
            </TimelineItem>
            <TimelineItem step=3.0>
                <TimelineHeader>
                    <TimelineSeparator class="bg-input! group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:left-2.5 group-data-[orientation=horizontal]/timeline:w-[calc(100%-2.25rem)]" />
                    <TimelineDate>"Jun 2025"</TimelineDate>
                    <TimelineTitle class="flex items-center gap-2">
                        "v2.0"
                        <Badge variant=BadgeVariant::PrimaryLight size=BadgeSize::Sm>"Current"</Badge>
                    </TimelineTitle>
                    <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none", "bg-primary text-primary-foreground")>
                        <Icon icon=lucide::PLAY_ICON class="size-3" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent class="text-xs">"Major Update"</TimelineContent>
            </TimelineItem>
            <TimelineItem step=4.0>
                <TimelineHeader>
                    <TimelineSeparator class="bg-input! group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:left-2.5 group-data-[orientation=horizontal]/timeline:w-[calc(100%-2.25rem)]" />
                    <TimelineDate>"Sep 2025"</TimelineDate>
                    <TimelineTitle class="flex items-center gap-2">"v2.1"</TimelineTitle>
                    <TimelineIndicator class=cn!("flex size-6 items-center justify-center border-none", "bg-muted text-muted-foreground")>
                        <Icon icon=lucide::CIRCLE_ICON class="size-3" />
                    </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent class="text-xs">"Improvements"</TimelineContent>
            </TimelineItem>
        </Timeline>
    }
}
