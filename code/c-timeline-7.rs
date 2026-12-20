use leptos::prelude::*;
use rustui::*;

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
