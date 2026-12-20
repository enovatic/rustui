use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

const REPLY: &str = r#"Use the streaming helper, then render it:

```tsx
const { messages } = useChat({ api: "/api/chat" })
```

That keeps the transcript in sync."#;

#[component]
pub fn CCodeBlock4() -> impl IntoView {
    let length = RwSignal::new(0);
    Effect::new(move |_| {
        if length.get() < REPLY.len()
            && let Ok(timer) = set_timeout_with_handle(move || length.update(|n| *n += 4), Duration::from_millis(30))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let is_streaming = move || length.get() < REPLY.len();
    let parts = Memo::new(move |_| markdown_fences(&REPLY[..length.get().min(REPLY.len())]));
    // Un bloc dont la fin n'est pas arrivée est déjà rendu : il porte `open`.
    let part = move |index: usize| {
        let part = Memo::new(move |_| parts.with(|parts| parts.get(index).cloned()));
        let kind = Memo::new(move |_| part.with(|part| part.as_ref().map(|part| part.kind)));
        let content = move || part.get().map(|part| part.content).unwrap_or_default();
        move || match kind.get()? {
            CodeBlockMarkdownKind::Text => {
                Some(view! { <p class="text-sm whitespace-pre-wrap">{content}</p> }.into_any())
            }
            CodeBlockMarkdownKind::Code => {
                let language = Signal::derive(move || part.get().and_then(|part| part.language));
                let streaming = Signal::derive(move || is_streaming() && part.get().is_some_and(|part| part.open));
                Some(
                    view! {
                        <CodeBlock code=Signal::derive(content) language=language streaming=streaming>
                            <CodeBlockCopyButton />
                        </CodeBlock>
                    }
                    .into_any(),
                )
            }
        }
    };
    view! {
        <Frame dense=true class="w-full max-w-2xl">
            <FrameHeader>
                <FrameTitle>"Assistant"</FrameTitle>
                <FrameDescription>"Generated responses may contain mistakes."</FrameDescription>
            </FrameHeader>
            <FramePanel class="flex flex-col gap-4">
                <div class="flex gap-3">
                    <Avatar class="size-7 shrink-0 rounded-full">
                        <AvatarImage
                            src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80"
                            alt="Mira Stone"
                        />
                        <AvatarFallback class="text-[10px] font-medium">"MS"</AvatarFallback>
                    </Avatar>
                    <p class="pt-1 text-sm">"How do I stream chat messages?"</p>
                </div>
                <div class="flex gap-3">
                    <Avatar class="size-7 shrink-0 rounded-full">
                        <AvatarFallback class="bg-muted text-muted-foreground text-[10px] font-medium">
                            "AI"
                        </AvatarFallback>
                    </Avatar>
                    <div class="flex min-w-0 flex-1 flex-col gap-2 pt-1">
                        <For each=move || 0..parts.read().len() key=|index| *index children=part />
                    </div>
                </div>
            </FramePanel>
        </Frame>
    }
}
