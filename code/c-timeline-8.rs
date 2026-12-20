use leptos::prelude::*;
use rustui::*;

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
