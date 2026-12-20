use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CMessage2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Message>
                <MessageAvatar class="overflow-visible">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                        <AvatarFallback>"MR"</AvatarFallback>
                        <AvatarBadge class="bg-green-500">
                            <span class="sr-only">"Online"</span>
                        </AvatarBadge>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "eu-west checkout is timing out. It started around 14:05."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Looking now. Is it every request or one route?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageAvatar class="overflow-visible">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                        <AvatarFallback>"MR"</AvatarFallback>
                        <AvatarBadge class="bg-green-500">
                            <span class="sr-only">"Online"</span>
                        </AvatarBadge>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "Only POST /api/checkout/confirm. p95 went from 240ms to 3.1s and the error rate is sitting at 4.2 percent. Every other route in the region is flat."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Pulling the traces for that window now."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}
