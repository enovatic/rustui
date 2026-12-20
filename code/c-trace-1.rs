use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const PATCH: &str = r#"export const csp = {
  frameSrc: ["'self'"],
  frameSrc: ["'self'", "*.stripe.com"],
  connectSrc: ["'self'", "*.stripe.com"],
}"#;

const TEST_OUTPUT: &str = "✓ middleware/csp.test.ts (12 tests)
Tests  12 passed";

const LINT_OUTPUT: &str = "middleware/csp.ts
  14:7  error  'nonce' is unused";

#[component]
pub fn CTrace1() -> impl IntoView {
    view! {
        <div class="w-full max-w-md text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::SEARCH_ICON />
                    </TraceIcon>
                    <TraceTitle>"Searched the codebase for frameSrc"</TraceTitle>
                    <TraceDescription>"3 results"</TraceDescription>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::PENCIL_ICON />
                            </TraceIcon>
                            <TraceTitle>"Edited middleware/csp.ts"</TraceTitle>
                            <TraceDescription>"+2 -1"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock
                            code=PATCH
                            language="typescript"
                            diff=CodeBlockDiffSpec { added: [3, 4].into(), removed: [2].into() }
                            label="Patch for middleware/csp.ts"
                        />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::TERMINAL_ICON />
                            </TraceIcon>
                            <TraceTitle>"Ran pnpm vitest run csp"</TraceTitle>
                            <TraceDescription>"12 passed"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock code=TEST_OUTPUT language="bash" highlight=false label="Test output" />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=TraceLineStatus::Error>
                            <TraceIcon>
                                <Icon icon=lucide::TERMINAL_ICON />
                            </TraceIcon>
                            <TraceTitle>"pnpm lint failed with 1 error"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock
                            code=LINT_OUTPUT
                            language="bash"
                            line_levels=CodeBlockLevelSpec { error: [2].into(), ..Default::default() }
                            label="Lint output"
                        />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceLine status=TraceLineStatus::Running>
                    <TraceIcon>
                        <Icon icon=lucide::PENCIL_ICON />
                    </TraceIcon>
                    <TraceTitle>"Removing the unused nonce"</TraceTitle>
                </TraceLine>
            </Trace>
        </div>
    }
}
