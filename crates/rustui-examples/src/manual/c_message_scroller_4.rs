use leptos::prelude::*;
use rustui::*;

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

/// The closing exchange is taller than the frame on purpose: when it fits, `end` and `last-anchor` land on the same place.
const TURNS: [Turn; 8] = [
    Turn {
        id: "th_2m6r7d_1",
        role: Role::User,
        text: "Churn is up for the second month running. Where is it concentrated?",
    },
    Turn {
        id: "th_2m6r7d_2",
        role: Role::Assistant,
        text: "Almost all of it is on the starter tier, and almost all of that is inside the first 30 days.\n\nGrowth and scale are flat within noise, so nothing here points at a pricing problem on the paid tiers.",
    },
    Turn { id: "th_2m6r7d_3", role: Role::User, text: "Is it the same accounts every month?" },
    Turn {
        id: "th_2m6r7d_4",
        role: Role::Assistant,
        text: "No. The starter cohort turns over completely, which makes this a first month experience problem rather than a slow leak.\n\nAccounts that survive month one behave like every other cohort we have measured.",
    },
    Turn { id: "th_2m6r7d_5", role: Role::User, text: "What do the ones who leave do before they go?" },
    Turn {
        id: "th_2m6r7d_6",
        role: Role::Assistant,
        text: "They create a workspace, import once, and never invite anyone.\n\nA second seat is the strongest single predictor we have. Accounts that add one in the first week churn at about a third of the rate.",
    },
    Turn {
        id: "th_2m6r7d_7",
        role: Role::User,
        text: "Give me the full breakdown so I can take it into the pricing review.",
    },
    Turn {
        id: "th_2m6r7d_8",
        role: Role::Assistant,
        text: "Starter is 84 percent of cancellations and 11 percent of revenue, so the revenue impact is much smaller than the count suggests. Median tenure before cancelling is 19 days.\n\nGrowth is 9 percent of cancellations and 38 percent of revenue, with a median tenure over 11 months, and most of those are consolidations onto one annual plan rather than losses. Scale is the remaining 7 percent, all contract driven and all known in advance.\n\nThe recommendation is to stop reading this as one number. Starter churn is an activation problem and belongs to onboarding, growth churn is a plan shape problem, and scale churn is a renewal conversation that already has an owner.",
    },
];

const POSITIONS: [(&str, MessageScrollPosition); 3] = [
    ("start", MessageScrollPosition::Start),
    ("end", MessageScrollPosition::End),
    ("last-anchor", MessageScrollPosition::LastAnchor),
];

/// `scroll_anchor` marks the row that starts an exchange, so it goes on the question, never on the answer.
#[component]
fn Row(#[prop(into)] id: String, role: Role, #[prop(into)] text: String) -> impl IntoView {
    let is_user = role == Role::User;
    let align = if is_user { MessageAlign::End } else { MessageAlign::Start };
    view! {
        <MessageScrollerItem message_id=id scroll_anchor=is_user>
            <Message align=align>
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
pub fn CMessageScroller4() -> impl IntoView {
    let chosen = RwSignal::new("last-anchor".to_string());
    let position = Signal::derive(move || {
        POSITIONS.iter().find(|(name, _)| *name == chosen.get()).map(|(_, position)| *position).unwrap_or_default()
    });
    view! {
        <Card class="h-120 w-full max-w-2xl gap-0 overflow-hidden py-0">
            <CardHeader class="shrink-0 border-b py-4">
                <CardTitle>"Churn by plan tier"</CardTitle>
                <CardDescription>"Reopened 3 days later"</CardDescription>
            </CardHeader>
            <CardContent class="min-h-0 flex-1 p-0">
                // Where a thread opens, not a scroll command: changing it reads as reopening the thread.
                <MessageScrollerProvider default_position=position>
                    <MessageScroller>
                        <MessageScrollerViewport label="Saved thread transcript">
                            <MessageScrollerContent class="gap-5 p-(--card-spacing)">
                                <MessageScrollerItem>
                                    <Marker variant=MarkerVariant::Separator>
                                        <MarkerContent>"Tuesday"</MarkerContent>
                                    </Marker>
                                </MessageScrollerItem>
                                {TURNS.map(|turn| view! { <Row id=turn.id role=turn.role text=turn.text /> }).collect_view()}
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                        <MessageScrollerButton variant=ButtonVariant::Outline class="rounded-full shadow-sm" />
                    </MessageScroller>
                </MessageScrollerProvider>
            </CardContent>
            <CardFooter class="shrink-0 border-t py-4">
                <Tabs class="w-full" value=chosen on_value_change=move |value: String| chosen.set(value)>
                    <TabsList class="w-full">
                        {POSITIONS.map(|(name, _)| view! { <TabsTrigger value=name>{name}</TabsTrigger> }).collect_view()}
                    </TabsList>
                </Tabs>
            </CardFooter>
        </Card>
    }
}
