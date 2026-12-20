use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
