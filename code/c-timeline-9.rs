use leptos::prelude::*;
use rustui::*;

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
