use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBubble2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-3">
            <Bubble variant=BubbleVariant::Secondary align=BubbleAlign::Start>
                <BubbleContent>"Deploy 3.4.2 is queued behind two migrations."</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                <BubbleContent>"Go ahead. I will watch the error rate."</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Muted align=BubbleAlign::Start>
                <BubbleContent>"Migration 2 of 2 finished in 41s."</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Destructive align=BubbleAlign::Start>
                <BubbleContent>
                    "Step 5 failed. The events worker did not come back after the restart."
                </BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Outline align=BubbleAlign::Start>
                <BubbleContent>
                    "stripe-webhook.ts returned 500 on charge.refunded, 41 events queued"
                </BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Tinted align=BubbleAlign::End>
                <BubbleContent>"Restart the worker and retry step 5."</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Ghost align=BubbleAlign::Start>
                <BubbleContent>
                    "The worker came back and step 5 replayed all 41 queued events without a second failure. I have left the retry window at 60 seconds so a slow processor cannot drop another refund."
                </BubbleContent>
            </Bubble>
        </div>
    }
}
