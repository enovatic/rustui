use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

const ANSWER: &str = "The tax service began retrying every confirm call at 14:05, twice at 400ms each, so p95 on POST /api/checkout/confirm went from 240ms to 3.1s. The database was never the bottleneck: connection wait stayed under 5ms for the whole window. Rolling the tax client back to 1.8.3 at 14:41 returned p95 to 260ms within two minutes.";
const PENDING: Duration = Duration::from_millis(900);
const STEP: Duration = Duration::from_millis(24);
const STEP_CHARS: usize = 4;

fn prefers_reduced_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches())
}

#[component]
pub fn CMessage7() -> impl IntoView {
    let revealed = RwSignal::new(0);
    Effect::new(move |_| {
        let count = revealed.get();
        if count >= ANSWER.len() {
            return;
        }
        // Qui demande moins de mouvement veut le texte, pas le même effet accéléré.
        if prefers_reduced_motion() {
            revealed.set(ANSWER.len());
            return;
        }
        let reveal = move || revealed.set((count + STEP_CHARS).min(ANSWER.len()));
        if let Ok(timer) = set_timeout_with_handle(reveal, if count == 0 { PENDING } else { STEP }) {
            on_cleanup(move || timer.clear());
        }
    });
    let is_waiting = Memo::new(move |_| revealed.get() == 0);
    let is_done = Memo::new(move |_| revealed.get() >= ANSWER.len());
    let status = move || match (is_done.get(), is_waiting.get()) {
        (true, _) => "Reply ready",
        (_, true) => "Generating reply",
        _ => "",
    };
    let content = move || {
        if is_waiting.get() {
            return view! {
                <Marker>
                    <MarkerIcon>
                        <Spinner />
                    </MarkerIcon>
                    <MarkerContent>
                        <span class="animate-pulse motion-reduce:animate-none">
                            "Reading the 14:00 to 14:10 trace..."
                        </span>
                    </MarkerContent>
                </Marker>
            }
            .into_any();
        }
        let caret = move || {
            (!is_done.get()).then(|| {
                view! {
                    <span
                        aria-hidden="true"
                        class="bg-foreground ms-0.5 inline-block h-[1em] w-0.5 translate-y-0.5"
                    />
                }
            })
        };
        view! { <p class="whitespace-pre-wrap">{move || &ANSWER[..revealed.get()]} {caret}</p> }.into_any()
    };
    let on_replay = move |_| {
        revealed.maybe_update(|revealed| std::mem::take(revealed) != 0);
    };
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-6">
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Why did eu-west checkout latency spike at 14:05?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    // Annoncer chaque morceau hacherait la réponse : seuls le début et la fin le sont.
                    <span role="status" class="sr-only">
                        {status}
                    </span>
                    <Bubble variant=BubbleVariant::Ghost attr:aria-busy=move || (!is_done.get()).to_string()>
                        <BubbleContent>{content}</BubbleContent>
                    </Bubble>
                    <MessageFooter class="gap-2">
                        <span class="tabular-nums">"14:45"</span>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Xs
                            on:click=on_replay
                        >
                            "Replay"
                        </Button>
                    </MessageFooter>
                </MessageContent>
            </Message>
        </div>
    }
}
