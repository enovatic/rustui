use leptos::prelude::*;
use rustui::*;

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
