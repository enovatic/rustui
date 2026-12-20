use leptos::prelude::*;
use leptos::web_sys::SubmitEvent;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const PHOTO: &str = "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80";

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

#[derive(Clone)]
struct Turn {
    id: String,
    role: Role,
    text: String,
}

const SEEDED: [(&str, Role, &str); 5] = [
    ("th_4b8t2v_1", Role::User, "Draft the release notes for 3.4 from the merged pull requests."),
    (
        "th_4b8t2v_2",
        Role::Assistant,
        "Here is a first pass, grouped the way the changelog already reads.\n\nTwo entries need a decision from you. The webhook acknowledgement change is breaking for anyone parsing the 500, and the export worker change moves a default.",
    ),
    ("th_4b8t2v_3", Role::User, "Keep the breaking one at the top."),
    (
        "th_4b8t2v_4",
        Role::Assistant,
        "Moved. Breaking changes lead, then features, then fixes.\n\nI also pulled the migration note out of the fix list, because the people who skip that section are the ones who need it.",
    ),
    (
        "th_4b8t2v_5",
        Role::Assistant,
        "The draft is in the shared doc. Ask for any section and I will rewrite it in place.",
    ),
];

/// Canned answers, taken in turn so a second send never repeats the first.
const REPLIES: [&str; 3] = [
    "Pulled that into the draft. It sits under Breaking changes with the upgrade note directly beneath it.\n\nI kept the wording to a single line, since the detail belongs on the docs page the entry links to.",
    "Done, and I left the previous text beside it so you can compare the two.\n\nNothing else moved. The ordering rules are still breaking, then features, then fixes.",
    "That one needs a decision rather than an edit. The change sits behind a flag, so it reads as a feature for anyone who opts in and as nothing at all for everyone else.\n\nTell me which framing you want and I will write it both ways.",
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
pub fn CMessageScroller3() -> impl IntoView {
    let seeded = SEEDED.map(|(id, role, text)| Turn { id: id.to_string(), role, text: text.to_string() });
    let turns = RwSignal::new(seeded.to_vec());
    let draft = RwSignal::new(String::new());
    let round = StoredValue::new(0_usize);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    on_cleanup(stop);
    let send = move |ev: SubmitEvent| {
        ev.prevent_default();
        let text = draft.get_untracked().trim().to_string();
        if text.is_empty() {
            return;
        }
        // Ids come off a counter that only climbs: a reused one would rebuild the rows above and lose the scroll position.
        let turn = round.get_value();
        round.set_value(turn + 1);
        draft.set(String::new());
        turns.write().push(Turn { id: format!("th_4b8t2v_q{turn}"), role: Role::User, text });
        // A new question replaces the pending answer of the one before.
        stop();
        let answer = move || {
            let text = REPLIES[turn % REPLIES.len()].to_string();
            turns.write().push(Turn { id: format!("th_4b8t2v_a{turn}"), role: Role::Assistant, text });
        };
        timer.set_value(set_timeout_with_handle(answer, Duration::from_millis(900)).ok());
    };
    let empty = Signal::derive(move || draft.read().trim().is_empty());
    view! {
        <Card class="h-120 w-full max-w-2xl gap-0 overflow-hidden py-0">
            <CardHeader class="shrink-0 border-b py-4">
                <CardTitle>"Q3 release notes draft"</CardTitle>
                <CardDescription>"Anchored turns, 64px peek"</CardDescription>
            </CardHeader>
            <CardContent class="min-h-0 flex-1 p-0">
                // The peek is only read on a row that carries `scroll_anchor`.
                <MessageScrollerProvider previous_peek=64.0 scroll_margin=16.0>
                    <MessageScroller>
                        <MessageScrollerViewport label="Release notes thread">
                            <MessageScrollerContent class="gap-5 p-(--card-spacing)">
                                <For
                                    each=move || turns.get()
                                    key=|turn| turn.id.clone()
                                    children=|turn| view! { <Row id=turn.id role=turn.role text=turn.text /> }
                                />
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </MessageScrollerProvider>
            </CardContent>
            <CardFooter class="shrink-0 border-t py-4">
                // A real form: the button and Enter in the field go through one handler.
                <form class="w-full" on:submit=send>
                    <InputGroup>
                        <InputGroupInput
                            attr:aria-label="Message Nimbus"
                            attr:placeholder="Ask about the 3.4 release notes"
                            attr:value=move || draft.get()
                            prop:value=move || draft.get()
                            on:input=move |ev| draft.set(event_target_value(&ev))
                        />
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            <InputGroupButton
                                r#type="submit"
                                size=InputGroupButtonSize::IconSm
                                variant=ButtonVariant::Default
                                disabled=empty
                            >
                                <Icon icon=lucide::ARROW_UP_ICON />
                                <span class="sr-only">"Send"</span>
                            </InputGroupButton>
                        </InputGroupAddon>
                    </InputGroup>
                </form>
            </CardFooter>
        </Card>
    }
}
