use leptos::prelude::*;
use rustui::*;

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
