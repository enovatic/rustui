use leptos::prelude::*;
use rustui::*;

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
