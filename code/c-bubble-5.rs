use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
