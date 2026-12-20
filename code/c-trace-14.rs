use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone)]
struct Attempt {
    number: usize,
    at: String,
    is_ok: bool,
    title: String,
    body: &'static str,
    language: &'static str,
}

const PAYLOAD: &str = r#"{
  "id": "evt_3Q9xLm2",
  "type": "invoice.paid",
  "invoice": "in_1Q9xKt",
  "amount_paid": 18400
}"#;

fn history() -> Vec<Attempt> {
    vec![
        Attempt {
            number: 1,
            at: "14:02:11".into(),
            is_ok: false,
            title: "Attempt 1 timed out after 30s".into(),
            body: "No response from hooks.northwind.dev within 30000 ms",
            language: "bash",
        },
        Attempt {
            number: 2,
            at: "14:03:12".into(),
            is_ok: false,
            title: "Attempt 2 failed with 500".into(),
            body: r#"{ "error": "database is in recovery mode" }"#,
            language: "json",
        },
        Attempt {
            number: 3,
            at: "14:07:40".into(),
            is_ok: true,
            title: "Attempt 3 delivered, 200 in 214 ms".into(),
            body: PAYLOAD,
            language: "json",
        },
    ]
}

#[component]
pub fn CTrace14() -> impl IntoView {
    let attempts = RwSignal::new(history());
    let is_sending = RwSignal::new(false);
    let status_ref = NodeRef::<html::P>::new();
    Effect::new(move |_| {
        if !is_sending.get() {
            return;
        }
        let deliver = move || {
            let number = attempts.read_untracked().len() + 1;
            attempts.write().push(Attempt {
                number,
                at: js_sys::Date::new_0().to_locale_time_string("en-GB").into(),
                is_ok: true,
                title: format!("Attempt {number} delivered, 200 in 188 ms"),
                body: PAYLOAD,
                language: "json",
            });
            is_sending.set(false);
        };
        if let Ok(timer) = set_timeout_with_handle(deliver, Duration::from_millis(1400)) {
            on_cleanup(move || timer.clear());
        }
    });
    // L'envoi le plus récent s'ouvre à son arrivée, sans refermer le précédent.
    let row = move |attempt: Attempt| {
        let is_last = attempts.with_untracked(|attempts| attempt.number == attempts.len());
        let Attempt { at, is_ok, title, body, language, .. } = attempt;
        view! {
            <TraceCollapsible default_open=is_last>
                <TraceCollapsibleTrigger>
                    <TraceLine status=Signal::stored((!is_ok).then_some(TraceLineStatus::Error))>
                        <TraceIcon>
                            <Icon icon=lucide::WEBHOOK_ICON />
                        </TraceIcon>
                        <TraceTitle>{title}</TraceTitle>
                        <TraceDescription>{at}</TraceDescription>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock
                        code=body
                        language=language
                        highlight=language == "json"
                        label=if is_ok { "Request payload" } else { "Response" }
                        wrap=true
                    />
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
    };
    let sending = move || {
        is_sending.get().then(|| {
            view! {
                <TraceLine status=TraceLineStatus::Running>
                    <TraceIcon>
                        <Icon icon=lucide::WEBHOOK_ICON />
                    </TraceIcon>
                    <TraceTitle>"Sending attempt " {move || attempts.read().len() + 1}</TraceTitle>
                </TraceLine>
            }
        })
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <For each=move || attempts.get() key=|attempt| attempt.number children=row />
                {sending}
            </Trace>
            <div class="flex items-center gap-3">
                // Le bouton se désactive lui-même : le focus passe à la ligne d'état.
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=is_sending
                    on:click=move |_| {
                        if let Some(status) = status_ref.get_untracked() {
                            let _ = status.focus();
                        }
                        is_sending.set(true);
                    }
                >
                    "Resend event"
                </Button>
                <p
                    node_ref=status_ref
                    role="status"
                    tabindex="-1"
                    class="text-muted-foreground text-xs outline-none"
                >
                    {move || {
                        if is_sending.get() { "Sending".into() } else { format!("{} attempts", attempts.read().len()) }
                    }}
                </p>
            </div>
        </div>
    }
}
