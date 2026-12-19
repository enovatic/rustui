use leptos::prelude::*;
use rustui::*;

/// Sortie brute d'un terminal, avec ses codes de couleur.
const STDOUT: &str = concat!(
    "\u{1b}[1m$ vitest run tests/checkout\u{1b}[0m\n",
    "\n",
    " \u{1b}[32m✓\u{1b}[0m tests/checkout/totals.test.ts \u{1b}[90m(8 tests)\u{1b}[0m \u{1b}[33m41ms\u{1b}[0m\n",
    " \u{1b}[32m✓\u{1b}[0m tests/checkout/coupons.test.ts \u{1b}[90m(5 tests)\u{1b}[0m \u{1b}[33m12ms\u{1b}[0m\n",
    " \u{1b}[31m✗\u{1b}[0m tests/checkout/refunds.test.ts \u{1b}[90m(3 tests)\u{1b}[0m\n",
    "   \u{1b}[31mAssertionError\u{1b}[0m: expected \u{1b}[36m402\u{1b}[0m to be \u{1b}[36m204\u{1b}[0m\n",
    "   \u{1b}[90mat\u{1b}[0m refunds.test.ts\u{1b}[90m:\u{1b}[0m\u{1b}[33m18\u{1b}[0m\n",
    "\n",
    " \u{1b}[1mTests\u{1b}[0m  \u{1b}[32m13 passed\u{1b}[0m \u{1b}[90m|\u{1b}[0m \u{1b}[31m1 failed\u{1b}[0m \u{1b}[90m(14)\u{1b}[0m",
);

#[component]
pub fn CCodeBlock27() -> impl IntoView {
    view! {
        <div class="dark w-full max-w-2xl">
            <CodeBlock lines=ansi_to_lines(STDOUT, 1) label="Test run output">
                <CodeBlockHeader>
                    <CodeBlockTitle>"Terminal"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
