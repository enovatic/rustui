use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export function useTheme() {
  const [theme, setTheme] = useState<"light" | "dark">("light")
  const toggle = () => setTheme((value) => (value === "light" ? "dark" : "light"))
  return { theme, toggle }
}"#;

/// Le thème `CSS_VARIABLES` ne contient pas de couleurs mais des variables : ces lignes les choisissent.
const PALETTE: &str = concat!(
    "w-full max-w-2xl ",
    "[--code-token-keyword:var(--color-rose-600)] ",
    "[--code-token-function:var(--color-violet-600)] ",
    "[--code-token-string:var(--color-emerald-600)] ",
    "[--code-token-string-expression:var(--color-emerald-600)] ",
    "[--code-token-constant:var(--color-sky-600)] ",
    "[--code-token-parameter:var(--color-amber-600)] ",
    "[--code-token-comment:var(--muted-foreground)] ",
    "[--code-token-punctuation:var(--foreground)] ",
    "[--code-foreground:var(--foreground)] ",
    "dark:[--code-token-keyword:var(--color-rose-400)] ",
    "dark:[--code-token-function:var(--color-violet-400)] ",
    "dark:[--code-token-string:var(--color-emerald-400)] ",
    "dark:[--code-token-string-expression:var(--color-emerald-400)] ",
    "dark:[--code-token-constant:var(--color-sky-400)] ",
    "dark:[--code-token-parameter:var(--color-amber-400)]",
);

#[component]
pub fn CCodeBlock19() -> impl IntoView {
    view! {
        <CodeBlock
            code=CODE
            language="typescript"
            show_line_numbers=true
            themes=CodeBlockThemes { light: &CSS_VARIABLES, dark: &CSS_VARIABLES }
            class=PALETTE
        >
            <CodeBlockHeader>
                <CodeBlockTitle>"use-theme.ts"</CodeBlockTitle>
                <div class="ml-auto flex items-center gap-1.5">
                    <span class="text-muted-foreground text-xs">"Colors from design tokens"</span>
                    <CodeBlockCopyButton />
                </div>
            </CodeBlockHeader>
            <ScrollArea class="rounded-[inherit] **:data-[slot=scroll-area-viewport]:max-h-72">
                <CodeBlockContent />
                <ScrollBar orientation=Orientation::Horizontal />
            </ScrollArea>
        </CodeBlock>
    }
}
