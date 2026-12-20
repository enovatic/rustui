use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
