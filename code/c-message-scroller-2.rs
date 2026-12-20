use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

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

const SETTLED: [Turn; 7] = [
    Turn {
        id: "th_7c1x8p_1",
        role: Role::User,
        text: "I want to reproduce the refund 500 locally before we patch anything.",
    },
    Turn {
        id: "th_7c1x8p_2",
        role: Role::Assistant,
        text: "Point the Stripe CLI at your local endpoint and trigger charge.refunded.\n\nA dashboard style refund arrives with no payment_intent, which is the exact shape production is failing on.",
    },
    Turn { id: "th_7c1x8p_3", role: Role::User, text: "The CLI payload has a payment_intent on it though." },
    Turn {
        id: "th_7c1x8p_4",
        role: Role::Assistant,
        text: "That is the default fixture. Override the field to null and the handler takes the branch you care about.\n\nThe rest of the fixture can stay as it is, the failing helper reads that one field and nothing else.",
    },
    Turn { id: "th_7c1x8p_5", role: Role::User, text: "Reproduced it, the 500 is right there in the log." },
    Turn {
        id: "th_7c1x8p_6",
        role: Role::Assistant,
        text: "That log line is the lookup helper throwing, three frames above the response.",
    },
    Turn { id: "th_7c1x8p_7", role: Role::User, text: "So what does the smallest safe fix look like?" },
];

/// The reply is sliced out of one string. A real client appends decoded chunks: the row grows the same way.
const REPLY: &str = "Move the acknowledgement above the work. Verify the signature, return 200, then hand the event to a queue.\n\nAfter that a null payment_intent is a job that retries on your own backoff, and Stripe sees a healthy endpoint the whole time. It also means one slow refund lookup can no longer time the webhook out.";

/// `scroll_anchor` marks the row that starts an exchange, so it goes on the question, never on the answer.
#[component]
fn Row(
    #[prop(into)] id: String,
    role: Role,
    #[prop(into)] text: Signal<String>,
    #[prop(into, optional)] streaming: Signal<bool>,
) -> impl IntoView {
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
                            <For
                                each=move || 0..text.get().split("\n\n").count()
                                key=|index| *index
                                children=move |index| {
                                    let paragraph = move || {
                                        text.read().split("\n\n").nth(index).filter(|text| !text.is_empty()).map(str::to_string)
                                    };
                                    view! { <p class="whitespace-pre-wrap">{paragraph}</p> }
                                }
                            />
                            {move || {
                                streaming.get().then(|| view! { <Spinner class="size-3" attr:aria-hidden="true" /> })
                            }}
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </MessageScrollerItem>
    }
}

#[component]
pub fn CMessageScroller2() -> impl IntoView {
    let length = RwSignal::new(0_usize);
    let done = Memo::new(move |_| length.get() >= REPLY.len());
    // One timeout per slice rather than an interval: a tab in the background resumes where it stopped.
    Effect::new(move |_| {
        if length.get() >= REPLY.len() {
            return;
        }
        if let Ok(timer) =
            set_timeout_with_handle(move || length.update(|length| *length += 4), Duration::from_millis(28))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let reply = Signal::derive(move || REPLY[..length.get().min(REPLY.len())].to_string());
    view! {
        <Card class="h-115 w-full max-w-2xl gap-0 overflow-hidden py-0">
            <CardHeader class="shrink-0 border-b py-4">
                <CardTitle>"Reproduce webhook failure"</CardTitle>
                <CardAction>
                    <Badge variant=Signal::derive(move || {
                        if done.get() { BadgeVariant::SuccessLight } else { BadgeVariant::PrimaryLight }
                    })>{move || if done.get() { "Answered" } else { "Working" }}</Badge>
                </CardAction>
            </CardHeader>
            <CardContent class="min-h-0 flex-1 p-0">
                // Follows the output only while the reader is at the end. The button takes the follow-up again.
                <MessageScrollerProvider auto_scroll=true>
                    <MessageScroller>
                        <MessageScrollerViewport label="Live agent run transcript">
                            // Busy while the text lands: the finished row is announced once instead of at every slice.
                            <MessageScrollerContent
                                class="gap-5 p-(--card-spacing)"
                                attr:aria-busy=move || (!done.get()).to_string()
                            >
                                {SETTLED
                                    .map(|turn| {
                                        view! { <Row id=turn.id role=turn.role text=Signal::stored(turn.text.to_string()) /> }
                                    })
                                    .collect_view()}
                                <Row
                                    id="th_7c1x8p_reply"
                                    role=Role::Assistant
                                    text=reply
                                    streaming=Signal::derive(move || !done.get())
                                />
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        <p role="status" aria-live="polite" class="sr-only">
                            {move || if done.get() { "Reply complete" } else { "Nimbus is replying" }}
                        </p>
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </MessageScrollerProvider>
            </CardContent>
            <CardFooter class="shrink-0 border-t py-4">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=move |_| length.set(0)>
                    "Replay stream"
                </Button>
            </CardFooter>
        </Card>
    }
}
