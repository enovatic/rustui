use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
