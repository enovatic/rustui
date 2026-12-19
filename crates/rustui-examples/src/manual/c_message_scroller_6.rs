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

const TURNS: [Turn; 12] = [
    Turn { id: "th_8n4d7s_q1", role: Role::User, text: "Walk me through the export incident from Friday." },
    Turn {
        id: "th_8n4d7s_2",
        role: Role::Assistant,
        text: "It ran from 09:42 to 11:06. One workspace saw empty exports and nobody saw an error.\n\nThe trigger was a saved view whose date range excluded everything recent, and an export inherits the active view.",
    },
    Turn { id: "th_8n4d7s_3", role: Role::Assistant, text: "No data was lost, and no other workspace was affected." },
    Turn { id: "th_8n4d7s_q2", role: Role::User, text: "Why did it take 84 minutes to find?" },
    Turn {
        id: "th_8n4d7s_5",
        role: Role::Assistant,
        text: "Because every signal read healthy. The jobs completed, the queue drained, and the error rate never moved.\n\nWe found it when support tied the ticket to the view change, not from an alert.",
    },
    Turn { id: "th_8n4d7s_q3", role: Role::User, text: "What would have caught it sooner?" },
    Turn {
        id: "th_8n4d7s_7",
        role: Role::Assistant,
        text: "A zero row export from a workspace that exported thousands the day before. That is the signal we do not have yet.\n\nIt is cheap to add, because the job already records the row count it wrote.",
    },
    Turn {
        id: "th_8n4d7s_8",
        role: Role::Assistant,
        text: "I drafted the threshold as a ratio rather than an absolute, so a genuinely small workspace never pages anyone.",
    },
    Turn { id: "th_8n4d7s_q4", role: Role::User, text: "Is the dialog change still the right fix?" },
    Turn {
        id: "th_8n4d7s_10",
        role: Role::Assistant,
        text: "Yes, and it stands on its own next to the alert. The dialog renders its row count after the request, so a zero currently reads as loading.\n\nShowing the active filter with a settled count turns a silent wrong answer into an obvious one.",
    },
    Turn { id: "th_8n4d7s_q5", role: Role::User, text: "Write it up for the review on Thursday." },
    Turn {
        id: "th_8n4d7s_12",
        role: Role::Assistant,
        text: "Written. Timeline, contributing factors, and the two actions with owners and dates.\n\nI kept the blameless framing and moved the raw timeline into an appendix, so the meeting can stay on the actions.",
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
fn TurnNavigator() -> impl IntoView {
    let scroller = use_message_scroller();
    let visibility = use_message_visibility();
    let questions = StoredValue::new(TURNS.into_iter().filter(|turn| turn.role == Role::User).collect::<Vec<_>>());
    let count = questions.with_value(Vec::len);
    let index = Memo::new(move |_| {
        let current = visibility.get().current_anchor;
        let at = |all: &Vec<Turn>| all.iter().position(|turn| Some(turn.id) == current.as_deref());
        questions.with_value(at).unwrap_or(0)
    });
    // The question lands at the top of the viewport, with its answer under it.
    let go_to = move |next: Option<usize>| {
        if let Some(turn) = next.and_then(|next| questions.with_value(|all| all.get(next).copied())) {
            scroller.scroll_to_message(turn.id, MessageScrollOptions::smooth());
        }
    };
    view! {
        <div class="flex w-full min-w-0 items-center gap-2">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=Signal::derive(move || index.get() == 0)
                attr:aria-label="Previous turn"
                on:click=move |_| go_to(index.get_untracked().checked_sub(1))
            >
                <Icon icon=lucide::CHEVRON_UP_ICON />
            </Button>
            <span class="text-muted-foreground min-w-0 flex-1 truncate text-center text-sm">
                <span class="text-foreground font-medium">"Turn "{move || index.get() + 1}" of "{count}</span>
                " "
                {move || questions.with_value(|all| all[index.get()].text)}
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=Signal::derive(move || index.get() + 1 >= count)
                attr:aria-label="Next turn"
                on:click=move |_| go_to(Some(index.get_untracked() + 1))
            >
                <Icon icon=lucide::CHEVRON_DOWN_ICON />
            </Button>
        </div>
    }
}

#[component]
pub fn CMessageScroller6() -> impl IntoView {
    view! {
        <Card class="h-115 w-full max-w-2xl gap-0 overflow-hidden py-0">
            // The provider wraps the whole card: the footer reads and drives the transcript from outside the scroll region.
            <MessageScrollerProvider scroll_margin=12.0>
                <CardHeader class="shrink-0 border-b py-4">
                    <CardTitle>"Export incident review"</CardTitle>
                    <CardDescription>"5 questions, 12 messages"</CardDescription>
                </CardHeader>
                <CardContent class="min-h-0 flex-1 p-0">
                    <MessageScroller>
                        <MessageScrollerViewport label="Incident review transcript">
                            <MessageScrollerContent class="gap-5 p-(--card-spacing)">
                                {TURNS.map(|turn| view! { <Row id=turn.id role=turn.role text=turn.text /> }).collect_view()}
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </CardContent>
                <CardFooter class="shrink-0 border-t py-4">
                    <TurnNavigator />
                </CardFooter>
            </MessageScrollerProvider>
        </Card>
    }
}
