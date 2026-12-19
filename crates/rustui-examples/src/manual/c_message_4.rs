use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

/// Deux réponses : régénérer doit montrer un texte différent, sinon le bouton semble cassé.
const DRAFTS: [[&str; 2]; 2] = [
    [
        "4.2 moves invoicing onto the new tax service, so EU orders now carry a VAT line on the PDF, the hosted receipt and the CSV export.",
        "Two smaller changes ride along: the billing portal keeps the filters you left it on, and a failed payment retries twice before it is marked overdue.",
    ],
    [
        "The headline in 4.2 is EU VAT. It is calculated per order rather than per account, and it shows up everywhere an amount does.",
        "We also cleared a long-standing annoyance in the billing portal: filters survive a reload, and overdue is only set after two failed retries.",
    ],
];

#[derive(Clone, Copy, PartialEq)]
enum Vote {
    Up,
    Down,
}

#[component]
pub fn CMessage4() -> impl IntoView {
    let draft_index = RwSignal::new(0);
    let vote = RwSignal::new(None::<Vote>);
    let copied = RwSignal::new(false);
    let clipboard = use_clipboard(Duration::ZERO);
    Effect::new(move |_| {
        if copied.get()
            && let Ok(timer) = set_timeout_with_handle(move || copied.set(false), Duration::from_millis(1600))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let on_copy = move |_| {
        clipboard.copy(DRAFTS[draft_index.get_untracked()].join("\n\n"));
        if !copied.get_untracked() {
            copied.set(true);
        }
    };
    // Une note vaut pour la réponse qui l'a reçue : régénérer l'efface.
    let on_regenerate = move |_| {
        draft_index.update(|index| *index = (*index + 1) % DRAFTS.len());
        vote.set(None);
    };
    let paragraphs = move || DRAFTS[draft_index.get()].map(|paragraph| view! { <p>{paragraph}</p> }).collect_view();
    let rating = move |own: Vote, label: &'static str, icon| {
        let is_pressed = move || vote.get() == Some(own);
        let variant =
            Signal::derive(move || if is_pressed() { ButtonVariant::Secondary } else { ButtonVariant::Ghost });
        view! {
            <Button
                r#type="button"
                variant=variant
                size=ButtonSize::IconXs
                attr:aria-label=label
                attr:title=label
                attr:aria-pressed=move || is_pressed().to_string()
                on:click=move |_| vote.update(|vote| *vote = Some(own).filter(|own| *vote != Some(*own)))
            >
                <Icon icon=icon />
            </Button>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-6">
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Summarise what changed in 4.2 for the customer note."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    // `aria-live` annonce la nouvelle réponse aux lecteurs d'écran.
                    <Bubble variant=BubbleVariant::Ghost attr:aria-live="polite">
                        <BubbleContent>
                            <div class="space-y-3">{paragraphs}</div>
                        </BubbleContent>
                    </Bubble>
                    <MessageFooter class="gap-0.5">
                        <span class="pe-1 tabular-nums">"09:41"</span>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconXs
                            attr:aria-label=move || if copied.get() { "Reply copied" } else { "Copy reply" }
                            attr:title=move || if copied.get() { "Copied" } else { "Copy" }
                            on:click=on_copy
                        >
                            <Icon icon=Signal::derive(move || {
                                if copied.get() { lucide::CHECK_ICON } else { lucide::COPY_ICON }
                            }) />
                        </Button>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconXs
                            attr:aria-label="Regenerate reply"
                            attr:title="Regenerate"
                            on:click=on_regenerate
                        >
                            <Icon icon=lucide::REFRESH_CW_ICON />
                        </Button>
                        {rating(Vote::Up, "Good reply", lucide::THUMBS_UP_ICON)}
                        {rating(Vote::Down, "Bad reply", lucide::THUMBS_DOWN_ICON)}
                    </MessageFooter>
                </MessageContent>
            </Message>
        </div>
    }
}
