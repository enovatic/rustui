use leptos::prelude::*;
use rustui::*;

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
