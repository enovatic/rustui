use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CMessage3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-7">
            <Message>
                <MessageContent>
                    <MessageHeader class="gap-1.5">
                        "Emma Wilson"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:38"</span>
                    </MessageHeader>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "The invoice template is missing the VAT line on EU orders."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "Fixed on the 4.2 branch. It ships with tonight's release."
                        </BubbleContent>
                    </Bubble>
                    <MessageFooter>"Read 09:41"</MessageFooter>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    <MessageHeader class="gap-1.5">
                        "Emma Wilson"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:42"</span>
                    </MessageHeader>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Then I will re-run the January batch once it is out."</BubbleContent>
                    </Bubble>
                    <MessageFooter class="gap-1.5">
                        <span>"Edited"</span>
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:44"</span>
                    </MessageFooter>
                </MessageContent>
            </Message>
        </div>
    }
}
