use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

const TARGET: &str = r#"export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: openai("gpt-5"),
    system: "You are a concise assistant.",
    messages,
    temperature: 0.2,
    maxOutputTokens: 1024,
  })

  result.usage.then((usage) => {
    metrics.record("chat.tokens", usage.totalTokens)
  })

  return result.toUIMessageStreamResponse()
}"#;

#[component]
pub fn CCodeBlock3() -> impl IntoView {
    let length = RwSignal::new(0);
    let is_done = Memo::new(move |_| length.get() >= TARGET.len());
    Effect::new(move |_| {
        if length.get() < TARGET.len()
            && let Ok(timer) = set_timeout_with_handle(move || length.update(|n| *n += 3), Duration::from_millis(24))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let badge =
        Signal::derive(move || if is_done.get() { BadgeVariant::SuccessLight } else { BadgeVariant::InfoLight });
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3">
            <CodeBlock
                code=Signal::derive(move || TARGET[..length.get().min(TARGET.len())].to_string())
                language="typescript"
                show_line_numbers=true
                streaming=Signal::derive(move || !is_done.get())
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>"app/api/chat/route.ts"</CodeBlockTitle>
                    <CodeBlockLanguage />
                    <div class="ml-auto flex items-center gap-1.5">
                        <Badge variant=badge>{move || if is_done.get() { "Complete" } else { "Generating" }}</Badge>
                        <CodeBlockCopyButton />
                    </div>
                </CodeBlockHeader>
                // La zone qui défile est la nôtre ; le bloc la retrouve et garde la fin en vue.
                <ScrollArea class="rounded-[inherit] **:data-[slot=scroll-area-viewport]:max-h-60">
                    <CodeBlockContent />
                    <ScrollBar orientation=Orientation::Horizontal />
                </ScrollArea>
            </CodeBlock>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="self-start"
                on:click=move |_| length.set(0)
            >
                "Replay stream"
            </Button>
        </div>
    }
}
