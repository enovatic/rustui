use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Ce que produit un choix : une réponse dans le fil, ou une page qui s'ouvre ailleurs.
enum Outcome {
    Reply(&'static str),
    Link(&'static str),
}

static OPTIONS: [(&str, Outcome); 3] = [
    ("Retry both invoices now", Outcome::Reply("Queued again. INV-4417 and INV-4419 go out on the next run.")),
    (
        "Hold them until I check the addresses",
        Outcome::Reply("Held. Neither invoice sends until you confirm the addresses."),
    ),
    ("Open the failed invoice log", Outcome::Link("#")),
];

#[component]
pub fn CBubble6() -> impl IntoView {
    let picked = RwSignal::new(None::<(&'static str, &'static str)>);
    let option = move |(label, outcome): &'static (&'static str, Outcome)| match *outcome {
        Outcome::Link(href) => view! {
            <Bubble variant=BubbleVariant::Tinted align=BubbleAlign::End>
                <BubbleContent render=As::a().attr("href", href)>
                    {*label}
                    <Icon icon=lucide::ARROW_UP_RIGHT_ICON class="ms-1 inline size-4 align-text-bottom" />
                </BubbleContent>
            </Bubble>
        }
        .into_any(),
        Outcome::Reply(reply) => {
            let pick = As::button().attr("type", "button").on_click(move || picked.set(Some((label, reply))));
            view! {
                <Bubble variant=BubbleVariant::Tinted align=BubbleAlign::End>
                    <BubbleContent render=pick>{*label}</BubbleContent>
                </Bubble>
            }
            .into_any()
        }
    };
    let thread = move || match picked.get() {
        None => view! { <BubbleGroup>{OPTIONS.iter().map(option).collect_view()}</BubbleGroup> }.into_any(),
        Some((label, reply)) => view! {
            <Bubble align=BubbleAlign::End>
                <BubbleContent>{label}</BubbleContent>
            </Bubble>
            <Bubble variant=BubbleVariant::Outline class="max-w-full">
                <BubbleContent>
                    {reply}
                    <div class="mt-3 flex flex-wrap gap-2">
                        <Button size=ButtonSize::Sm>"Check addresses"</Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                            "Notify the owner"
                        </Button>
                    </div>
                </BubbleContent>
            </Bubble>
        }
        .into_any(),
    };
    view! {
        <Card class="w-full max-w-sm">
            <CardContent class="flex flex-col gap-4">
                <Bubble variant=BubbleVariant::Muted>
                    <BubbleContent>"Two invoices failed to send last night. What do you want to do?"</BubbleContent>
                </Bubble>
                {thread}
            </CardContent>
        </Card>
    }
}
