use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBubble3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-5">
            <BubbleGroup>
                <span class="sr-only">"Marco said: "</span>
                <Bubble variant=BubbleVariant::Secondary align=BubbleAlign::Start>
                    <BubbleContent>"Pager has been quiet since midnight."</BubbleContent>
                </Bubble>
                <Bubble variant=BubbleVariant::Secondary align=BubbleAlign::Start>
                    <BubbleContent>"The retry queue drained at 02:10 and stayed at zero."</BubbleContent>
                </Bubble>
                <Bubble variant=BubbleVariant::Secondary align=BubbleAlign::Start>
                    <BubbleContent>"Runbook link is in the incident, third comment down."</BubbleContent>
                </Bubble>
            </BubbleGroup>
            <BubbleGroup>
                <span class="sr-only">"You said: "</span>
                <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                    <BubbleContent>"Thanks. Anything still open on the payments worker?"</BubbleContent>
                </Bubble>
            </BubbleGroup>
            <BubbleGroup>
                <span class="sr-only">"You said: "</span>
                <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                    <BubbleContent>
                        "I can pick up the backoff change this morning if nobody has started it."
                    </BubbleContent>
                </Bubble>
                <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                    <BubbleContent>"Otherwise I will watch the dashboard until standup."</BubbleContent>
                </Bubble>
            </BubbleGroup>
            <BubbleGroup>
                <span class="sr-only">"Marco said: "</span>
                <Bubble variant=BubbleVariant::Secondary align=BubbleAlign::Start>
                    <BubbleContent>"Not started, so it is yours. Ticket PLT-812."</BubbleContent>
                </Bubble>
            </BubbleGroup>
            <p class="text-muted-foreground self-end text-xs">"Delivered 9:41"</p>
        </div>
    }
}
