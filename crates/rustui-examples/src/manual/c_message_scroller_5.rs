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

const HISTORY: [Turn; 16] = [
    Turn {
        id: "th_5p3w9k_1",
        role: Role::User,
        text: "Pulling up ticket 4821. The customer says their exports have been empty since Friday.",
    },
    Turn {
        id: "th_5p3w9k_2",
        role: Role::Assistant,
        text: "Empty, not failing. Every job in that window finished with a zero row result.",
    },
    Turn { id: "th_5p3w9k_3", role: Role::User, text: "Same workspace every time?" },
    Turn {
        id: "th_5p3w9k_4",
        role: Role::Assistant,
        text: "One workspace, ws_3311. No other account shows the pattern.",
    },
    Turn { id: "th_5p3w9k_5", role: Role::User, text: "What changed for them on Friday?" },
    Turn {
        id: "th_5p3w9k_6",
        role: Role::Assistant,
        text: "They moved their default view onto a saved filter whose date range ends last Thursday.",
    },
    Turn { id: "th_5p3w9k_7", role: Role::User, text: "So the export is right and the filter is wrong." },
    Turn {
        id: "th_5p3w9k_8",
        role: Role::Assistant,
        text: "Right for the filter, yes. The export inherits the active view, and that view now excludes everything recent.",
    },
    Turn { id: "th_5p3w9k_9", role: Role::User, text: "Does the interface show them that range anywhere?" },
    Turn {
        id: "th_5p3w9k_10",
        role: Role::Assistant,
        text: "Only inside the filter chip, which is collapsed by default at their screen width.",
    },
    Turn { id: "th_5p3w9k_11", role: Role::User, text: "That is the actual bug then." },
    Turn {
        id: "th_5p3w9k_12",
        role: Role::Assistant,
        text: "It is at least why nobody caught it. The export dialog does show a row count, but it renders after the request, so a zero reads as loading.",
    },
    Turn { id: "th_5p3w9k_13", role: Role::User, text: "Can we tell them what to change today?" },
    Turn {
        id: "th_5p3w9k_14",
        role: Role::Assistant,
        text: "Clear the saved range on the view, or export from the unfiltered table. Either one gives them Friday onward straight away.",
    },
    Turn { id: "th_5p3w9k_15", role: Role::User, text: "Send that, then flag the dialog for the product review." },
    Turn {
        id: "th_5p3w9k_16",
        role: Role::Assistant,
        text: "Sent, and the dialog is on the review list with a screenshot attached.\n\nI left a note on the ticket too, so the next person reads the filter before they open the worker logs.",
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

/// Outside the scroll frame but inside the provider, which is where the hooks read from.
#[component]
fn HistoryChip() -> impl IntoView {
    let scrollable = use_message_scrollable();
    view! {
        <Badge variant=BadgeVariant::InfoLight>
            {move || if scrollable.get().start { "Earlier messages above" } else { "Top of thread" }}
        </Badge>
    }
}

#[component]
pub fn CMessageScroller5() -> impl IntoView {
    let count = RwSignal::new(6_usize);
    let loading = RwSignal::new(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    });
    let all_loaded = move || count.get() >= HISTORY.len();
    // Loading earlier messages is only a longer slice: the rows already there stay the same.
    let load = move |_| {
        loading.set(true);
        let arrive = move || {
            count.update(|count| *count = (*count + 5).min(HISTORY.len()));
            loading.set(false);
        };
        timer.set_value(set_timeout_with_handle(arrive, Duration::from_millis(700)).ok());
    };
    view! {
        <Card class="h-110 w-full max-w-2xl gap-0 overflow-hidden py-0">
            <MessageScrollerProvider>
                // The button stays in the header: as a first row it would hide that others arrived above.
                <CardHeader class="shrink-0 border-b py-4">
                    <CardTitle>"Support escalation"</CardTitle>
                    <CardDescription class="flex items-center gap-2">
                        <HistoryChip />
                        <span>{move || count.get()}" of "{HISTORY.len()}" messages"</span>
                    </CardDescription>
                    <CardAction>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || loading.get() || all_loaded())
                            on:click=load
                        >
                            {move || loading.get().then(|| view! { <Spinner class="size-3" attr:aria-hidden="true" /> })}
                            {move || if all_loaded() { "All loaded" } else { "Load earlier" }}
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="min-h-0 flex-1 p-0">
                    <MessageScroller>
                        <MessageScrollerViewport label="Support escalation transcript">
                            <MessageScrollerContent class="gap-5 p-(--card-spacing)">
                                <For
                                    each=move || HISTORY.into_iter().skip(HISTORY.len() - count.get())
                                    key=|turn| turn.id
                                    children=|turn| view! { <Row id=turn.id role=turn.role text=turn.text /> }
                                />
                                // Without an id, a row is only left out of the jumps and of the visible messages.
                                <MessageScrollerItem>
                                    <Marker variant=MarkerVariant::Separator>
                                        <MarkerContent>"Escalated to Sam Okafor"</MarkerContent>
                                    </Marker>
                                </MessageScrollerItem>
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </CardContent>
            </MessageScrollerProvider>
        </Card>
    }
}
