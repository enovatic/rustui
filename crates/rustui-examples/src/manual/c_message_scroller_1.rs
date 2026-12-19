use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const PHOTO: &str = "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80";

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

#[derive(Clone, Copy)]
struct Turn {
    /// Stable across renders: what a row is addressed by later, and what keeps it under the reader when others arrive above.
    id: &'static str,
    role: Role,
    text: &'static str,
}

const TURNS: [Turn; 9] = [
    Turn {
        id: "th_9f2k4m_1",
        role: Role::User,
        text: "Our Stripe webhook is returning 500 on charge.refunded. It started at 09:42 and 41 events are queued behind it.",
    },
    Turn {
        id: "th_9f2k4m_2",
        role: Role::Assistant,
        text: "The handler throws before it acknowledges, so Stripe keeps redelivering the same event.\n\nEvery retry lands on the same code path, which is why the queue grows instead of draining. No other event type on that endpoint is affected.",
    },
    Turn { id: "th_9f2k4m_3", role: Role::User, text: "What is actually throwing?" },
    Turn {
        id: "th_9f2k4m_4",
        role: Role::Assistant,
        text: "The refund branch reads charge.payment_intent, and that field is null for refunds created in the dashboard.\n\nThe null reaches the lookup helper, which throws before the 200 goes out. Card refunds carry the intent, dashboard refunds do not, so it only fires for a subset.",
    },
    Turn { id: "th_9f2k4m_5", role: Role::User, text: "Can we drain the queue without shipping anything?" },
    Turn {
        id: "th_9f2k4m_6",
        role: Role::Assistant,
        text: "Not safely. The queued events replay the same branch, so they would fail again and burn the retries you have left.\n\nShip the guard first, then replay. Stripe keeps failed events for three days, so the 41 are not at risk yet.",
    },
    Turn { id: "th_9f2k4m_7", role: Role::User, text: "Give me the smallest patch that unblocks it." },
    Turn {
        id: "th_9f2k4m_8",
        role: Role::Assistant,
        text: "Return 200 as soon as the signature verifies, then do the refund work on a queue. A webhook acknowledges receipt, not success.\n\nWith that in place a null payment_intent becomes a job that fails and retries on your side, instead of a 500 Stripe has to redeliver.",
    },
    Turn {
        id: "th_9f2k4m_9",
        role: Role::Assistant,
        text: "I drafted the change on a branch and left the replay script beside it. Want me to open the pull request?",
    },
];

/// `scroll_anchor` marks the row that starts an exchange, so it goes on the question, never on the answer.
#[component]
fn Row(#[prop(into)] id: String, role: Role, #[prop(into)] text: String) -> impl IntoView {
    let is_user = role == Role::User;
    let align = if is_user { MessageAlign::End } else { MessageAlign::Start };
    view! {
        <MessageScrollerItem message_id=id scroll_anchor=is_user>
            <Message align=align>
                <MessageAvatar class="size-8">
                    {if is_user {
                        view! {
                            <Avatar>
                                <AvatarImage src=PHOTO alt="Jonas Weber" />
                                <AvatarFallback>"JW"</AvatarFallback>
                            </Avatar>
                        }
                        .into_any()
                    } else {
                        view! {
                            <Icon icon=lucide::SPARKLES_ICON class="text-muted-foreground size-4" />
                            <span class="sr-only">"Nimbus"</span>
                        }
                        .into_any()
                    }}
                </MessageAvatar>
                <MessageContent>
                    <Bubble
                        variant=if is_user { BubbleVariant::Muted } else { BubbleVariant::Ghost }
                        align=if is_user { BubbleAlign::End } else { BubbleAlign::Start }
                    >
                        <BubbleContent class="space-y-2">
                            {text
                                .split("\n\n")
                                .map(|paragraph| view! { <p class="whitespace-pre-wrap">{paragraph.to_string()}</p> })
                                .collect_view()}
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </MessageScrollerItem>
    }
}

#[component]
pub fn CMessageScroller1() -> impl IntoView {
    view! {
        // The scroller fills its parent: without this fixed height, the page itself would scroll.
        <Card class="h-100 w-full max-w-2xl gap-0 overflow-hidden py-0">
            <CardHeader class="shrink-0 border-b py-4">
                <CardTitle>"Stripe webhook 500s on charge.refunded"</CardTitle>
                <CardDescription>"th_9f2k4m, 9 messages"</CardDescription>
            </CardHeader>
            <CardContent class="min-h-0 flex-1 p-0">
                <MessageScrollerProvider>
                    <MessageScroller>
                        <MessageScrollerViewport label="Webhook incident transcript">
                            <MessageScrollerContent class="gap-5 p-(--card-spacing)">
                                {TURNS.map(|turn| view! { <Row id=turn.id role=turn.role text=turn.text /> }).collect_view()}
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        // Beside the viewport, never inside: it would scroll away with the messages.
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </MessageScrollerProvider>
            </CardContent>
        </Card>
    }
}
