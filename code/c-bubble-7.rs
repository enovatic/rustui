use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBubble7() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-4">
            <Bubble variant=BubbleVariant::Muted align=BubbleAlign::End>
                <BubbleContent>"Summarise what changed in 3.4 for the release note."</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Ghost>
                <BubbleContent>
                    <div class="flex flex-col gap-3">
                        <p>
                            "3.4 is a reliability release. Nothing in it changes an API, and three fixes are worth naming in the note."
                        </p>
                        <h4 class="font-semibold">"What changed"</h4>
                        <ul class="marker:text-muted-foreground ms-4 list-disc space-y-1">
                            <li>
                                <strong class="font-medium">"Refund webhooks"</strong>
                                " retry for up to a minute, so a"
                                {" "}
                                <code class="bg-muted rounded-sm px-1 py-0.5 font-mono text-[0.85em]">
                                    "charge.refunded"
                                </code>
                                " "
                                {"event no longer drops when the processor is slow to answer."}
                            </li>
                            <li>
                                <strong class="font-medium">"Group membership"</strong>
                                " stays in step with the identity provider, including the removals that used to need a manual resync."
                            </li>
                            <li>
                                <strong class="font-medium">"CSV exports"</strong>
                                " finish at every accepted size. The 250MB ceiling that failed silently is gone."
                            </li>
                        </ul>
                        <p class="text-muted-foreground">
                            "Everything else is unchanged."
                            {" "}
                            <a href="#" class="underline underline-offset-4">"Open the full diff"</a>
                        </p>
                    </div>
                </BubbleContent>
            </Bubble>
        </div>
    }
}
