use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CMessage1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Message>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Staging is green on 4.2. Want me to promote it?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "Hold it. The billing migration has to go out in the same release."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Understood. The migration lands after the 2pm review."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Then I will cut the tag straight after."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}
