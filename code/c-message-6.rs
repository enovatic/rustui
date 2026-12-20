use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CMessage6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <MessageGroup>
                <Message>
                    <MessageAvatar />
                    <MessageContent>
                        <MessageHeader>"Alex Johnson"</MessageHeader>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>"I pulled the eu-west traces for 14:00 to 14:10."</BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
                <Message>
                    <MessageAvatar />
                    <MessageContent>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>"Every slow request goes through the tax service."</BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
                <Message>
                    <MessageAvatar>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                    </MessageAvatar>
                    <MessageContent>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>
                                "It is a retry loop, not the database. Two retries at 400ms each."
                            </BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
            </MessageGroup>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                        <AvatarFallback>"EW"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "That lines up with the 14:04 deploy. Rolling the tax client back."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}
