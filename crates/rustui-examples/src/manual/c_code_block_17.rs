use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export const contentSecurityPolicy = "default-src 'self'; script-src 'self' 'nonce-{NONCE}' https://cdn.example.com; style-src 'self' 'nonce-{NONCE}'; img-src 'self' data: https://images.example.com; font-src 'self' data:; connect-src 'self' https://api.example.com""#;

#[component]
pub fn CCodeBlock17() -> impl IntoView {
    let wrap = RwSignal::new(true);
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock code=CODE language="typescript" wrap=wrap on_wrap_change=move |next| wrap.set(next)>
                <CodeBlockHeader>
                    <CodeBlockTitle>"security-headers.ts"</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        <Badge variant=BadgeVariant::InfoLight>
                            {move || if wrap.get() { "Wrapped" } else { "Scrolling" }}
                        </Badge>
                        <CodeBlockWrapToggle size=ButtonSize::Xs />
                        <Separator orientation=Orientation::Vertical class="h-4" />
                        <CodeBlockCopyButton />
                    </div>
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
