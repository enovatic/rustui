// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/bubble (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBubble1() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader class="flex flex-row items-center gap-3 border-b">
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Lena Ortiz" />
                    <AvatarFallback>"LO"</AvatarFallback>
                </Avatar>
                <div class="flex min-w-0 flex-col gap-1">
                    <CardTitle>"Lena Ortiz"</CardTitle>
                    <CardDescription>"Billing support, replies in a few minutes"</CardDescription>
                </div>
            </CardHeader>
            <CardContent class="flex flex-col gap-3">
                <Bubble align=BubbleAlign::End variant=BubbleVariant::Default>
                    <BubbleContent>
                        <span class="sr-only">"You said: "</span>
                        "Invoice INV-4417 was charged twice on Tuesday. Can you take a look?"
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "Checking now. I can see two authorisations against INV-4417, both for $248.00."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "The second one was a retry after the processor timed out, so only the first should have settled."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::End variant=BubbleVariant::Default>
                    <BubbleContent>
                        <span class="sr-only">"You said: "</span>
                        "That matches the bank statement. Please refund the retry."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "Refunded. It leaves us today and reaches your card in 3 to 5 business days."
                    </BubbleContent>
                </Bubble>
            </CardContent>
        </Card>
    }
}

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

#[component]
pub fn CBubble4() -> impl IntoView {
    let reacted = RwSignal::new(false);
    view! {
        <Card class="w-full max-w-sm">
            <CardContent class="flex flex-col gap-8">
                <Bubble variant=BubbleVariant::Secondary>
                    <BubbleContent>"The new empty state shipped behind the flag."</BubbleContent>
                    <BubbleReactions attr:role="img" attr:aria-label="Reactions: thumbs up, party popper, and 2 more">
                        <span>"👍"</span>
                        <span>"🎉"</span>
                        <span>"+2"</span>
                    </BubbleReactions>
                </Bubble>
                <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                    <BubbleContent>"Rolling it out to the beta workspaces now."</BubbleContent>
                    <BubbleReactions align=BubbleReactionsAlign::Start>
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Xs class="hover:bg-foreground/10 dark:hover:bg-foreground/15 rounded-[inherit]" attr:aria-pressed=move || reacted.get().to_string() attr:aria-label=move || if reacted.get() { "React with a party popper, 4 so far" } else { "React with a party popper, 3 so far" } on:click=move |_| reacted.set(!reacted.get())>
                            <span aria-hidden="true">"🎉"</span>
                            <span class="group-aria-pressed/button:text-primary tabular-nums">
                                {move || if reacted.get() { "4" } else { "3" }}
                            </span>
                        </Button>
                    </BubbleReactions>
                </Bubble>
                <Bubble variant=BubbleVariant::Muted>
                    <BubbleContent>"Docs update is queued for tomorrow."</BubbleContent>
                    <BubbleReactions side=BubbleReactionsSide::Top align=BubbleReactionsAlign::Start attr:role="img" attr:aria-label="Reaction: eyes">
                        <span>"👀"</span>
                    </BubbleReactions>
                </Bubble>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CBubble5() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-4">
            <Bubble variant=BubbleVariant::Default align=BubbleAlign::End>
                <BubbleContent>"Why did checkout slow down last night?"</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Muted>
                <BubbleContent>
                    <Collapsible open=open on_open_change=move |next| open.set(next)>
                        <div class="flex flex-col gap-2">
                            <p>
                                "Checkout slowed down at 21:40 because the connection pool hit its ceiling and every new request queued behind one that was already running."
                            </p>
                            <CollapsibleContent>
                                <div class="flex flex-col gap-2">
                                    <p>
                                        "The payments worker had retried a batch of 1,200 webhook deliveries after a processor timeout, and each retry opened a connection of its own."
                                    </p>
                                    <p>
                                        "We raised the pool to 60 and capped the worker at 8 concurrent deliveries. The p95 was back under 400ms four minutes later."
                                    </p>
                                    <p>
                                        "The follow up is a backoff on that worker, so a single processor timeout cannot turn into a retry storm again."
                                    </p>
                                </div>
                            </CollapsibleContent>
                            <CollapsibleTrigger render=button_as(ButtonVariant::Link, ButtonSize::Sm).with_class("w-fit px-0")>
                                {move || if open.get() { "Show less" } else { "Show more" }}
                                <span data-open=move || open.get().to_string() class="inline-flex transition-transform data-[open=true]:rotate-180">
                                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                                </span>
                            </CollapsibleTrigger>
                        </div>
                    </Collapsible>
                </BubbleContent>
            </Bubble>
        </div>
    }
}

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
