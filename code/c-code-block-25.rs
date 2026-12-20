use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const FILE: &str = "use-mobile.ts";
const PATH: &str = "src/hooks/use-mobile.ts";

const CODE: &str = r#"import { useEffect, useState } from "react"

const MOBILE_BREAKPOINT = 768

export function useIsMobile() {
  const [isMobile, setIsMobile] = useState<boolean>()

  useEffect(() => {
    const mql = window.matchMedia("(max-width: 767px)")
    const onChange = () => {
      setIsMobile(window.innerWidth < MOBILE_BREAKPOINT)
    }
    mql.addEventListener("change", onChange)
    setIsMobile(window.innerWidth < MOBILE_BREAKPOINT)
    return () => mql.removeEventListener("change", onChange)
  }, [])

  return !!isMobile
}"#;

/// Cite la ligne, ou toutes celles qui sont choisies.
#[component]
fn AddToChat(line: usize, #[prop(into)] on_add: Callback<Vec<usize>>) -> impl IntoView {
    let selection = use_code_block_selection();
    let batch = Memo::new(move |_| {
        let lines = selection.selected_lines.get();
        if lines.is_empty() { vec![line] } else { lines }
    });
    let label = move || match batch.read().len() {
        1 => format!("Reference line {line} in the chat"),
        count => format!("Reference {count} selected lines in the chat"),
    };
    let title = move || match batch.read().len() {
        1 => format!("Reference line {line}"),
        count => format!("Reference {count} lines"),
    };
    view! {
        <Button
            size=ButtonSize::IconXs
            attr:aria-label=label
            attr:title=title
            on:click=move |_| {
                on_add.run(batch.get_untracked());
                selection.clear();
            }
            class="size-5"
        >
            <Icon icon=lucide::PLUS_ICON />
        </Button>
    }
}

#[component]
pub fn CCodeBlock25() -> impl IntoView {
    let refs = RwSignal::new(Vec::<usize>::new());
    let highlighted = RwSignal::new(None::<usize>);
    let is_empty = Memo::new(move |_| refs.read().is_empty());
    let add_lines = move |lines: Vec<usize>| {
        refs.update(|refs| {
            refs.extend(lines);
            refs.sort_unstable();
            refs.dedup();
        });
    };
    let chip = move |line: usize| {
        let is_highlighted = move || highlighted.get() == Some(line);
        let variant =
            Signal::derive(move || if is_highlighted() { BadgeVariant::PrimaryLight } else { BadgeVariant::Outline });
        view! {
            <Badge variant=variant attr:title=format!("{PATH}:{line}") class="gap-0.5 font-mono">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Xs
                    attr:aria-pressed=move || is_highlighted().to_string()
                    attr:aria-label=format!("Highlight line {line} in the code")
                    on:click=move |_| highlighted.update(|at| *at = (*at != Some(line)).then_some(line))
                    class="h-auto p-0 font-mono hover:bg-transparent"
                >
                    {FILE}
                    ":"
                    {line}
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconXs
                    attr:aria-label=format!("Remove the reference to line {line}")
                    on:click=move |_| {
                        refs.update(|refs| refs.retain(|other| *other != line));
                        highlighted.update(|at| *at = at.filter(|at| *at != line));
                    }
                    class="size-4 hover:bg-transparent [&_svg]:size-2.5"
                >
                    <Icon icon=lucide::XICON />
                </Button>
            </Badge>
        }
    };
    let chips = move || {
        if is_empty.get() {
            return view! { <span class="text-muted-foreground px-1 text-sm">"Ask about " {FILE} "..."</span> }
                .into_any();
        }
        view! { <For each=move || refs.get() key=|line| *line children=chip /> }.into_any()
    };
    let context = move || match refs.read().len() {
        0 => "No context yet".to_string(),
        1 => "1 line in context".to_string(),
        count => format!("{count} lines in context"),
    };
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3">
            <CodeBlock
                code=CODE
                language="typescript"
                show_line_numbers=true
                selectable=true
                highlighted_lines=Signal::derive(move || highlighted.get().into_iter().collect::<CodeBlockLineSpec>())
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>{FILE}</CodeBlockTitle>
                    <span class="text-muted-foreground ml-auto text-xs">"Press + on a line to reference it"</span>
                </CodeBlockHeader>
                <CodeBlockLineActions side=CodeBlockLineActionsSide::Gutter let:active>
                    <AddToChat line=active.line on_add=add_lines />
                </CodeBlockLineActions>
            </CodeBlock>
            <Card size=CardSize::Sm class="gap-2 p-3">
                <div class="flex flex-wrap items-center gap-1.5">{chips}</div>
                <div class="flex items-center gap-2">
                    <span class="text-muted-foreground text-xs">{context}</span>
                    <Button size=ButtonSize::Xs class="ml-auto" disabled=is_empty>
                        "Ask AI"
                    </Button>
                </div>
            </Card>
        </div>
    }
}
