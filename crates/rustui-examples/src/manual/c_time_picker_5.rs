use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CTimePicker5() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::MAIL_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle attr:id="digest-time-title">"Daily digest"</ItemTitle>
                    <ItemDescription attr:id="digest-time-description">
                        "Mentions, replies and new tasks, once a day."
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    // Hour granularity leaves 2 columns, hour and AM/PM, and every value lands on the hour ("09:00",
                    // "21:00"). The row title names the trigger, which adds its value: "Daily digest 09:00 AM".
                    <TimePicker
                        granularity=TimePickerGranularity::Hour
                        hour_cycle=TimePickerHourCycle::H12
                        default_value="09:00"
                        labelled_by="digest-time-title"
                        described_by="digest-time-description"
                    >
                        <TimePickerTrigger size=ButtonSize::Sm class="w-32" />
                        // The trigger sits at the row's end, so `Align::End` keeps the popover under the row instead of
                        // hanging past its edge.
                        <TimePickerContent align=Align::End />
                    </TimePicker>
                </ItemActions>
            </Item>
        </div>
    }
}
