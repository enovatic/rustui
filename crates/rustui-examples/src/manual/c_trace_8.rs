use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const ITEMS: [(&str, &str); 3] =
    [("@reui/c-data-grid-1", "example"), ("@reui/data-grid", "component"), ("button", "ui")];

/// Chemin, et vrai si le fichier vient d'être créé.
const FILES: [(&str, bool); 3] = [
    ("components/reui/data-grid/data-grid.tsx", true),
    ("components/ui/button.tsx", false),
    ("components/examples/c-data-grid-1.tsx", true),
];

const CSS: &str = "@theme inline {
  --color-success: var(--success);
  --color-info: var(--info);
  --color-warning: var(--warning);
}";

#[component]
pub fn CTrace8() -> impl IntoView {
    let created = FILES.iter().filter(|(_, is_created)| *is_created).count();
    let item = |(name, kind): (&'static str, &'static str)| {
        view! {
            <TraceLine>
                <TraceTitle>
                    <code>{name}</code>
                </TraceTitle>
                <TraceDescription>{kind}</TraceDescription>
            </TraceLine>
        }
    };
    let file = |(path, is_created): (&'static str, bool)| {
        if is_created {
            return view! {
                <a href="#">
                    <TraceLine>
                        <TraceTitle>"Created " {path}</TraceTitle>
                    </TraceLine>
                </a>
            }
            .into_any();
        }
        view! {
            <TraceLine>
                <TraceTitle>"Kept " {path} ", it already exists"</TraceTitle>
            </TraceLine>
        }
        .into_any()
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::TERMINAL_ICON />
                    </TraceIcon>
                    <TraceTitle>"Ran shadcn add @reui/c-data-grid-1"</TraceTitle>
                    <TraceDescription>"9.4s"</TraceDescription>
                </TraceLine>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::BOXES_ICON />
                            </TraceIcon>
                            <TraceTitle>"Resolved " {ITEMS.len()} " registry items"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{ITEMS.map(item).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::PACKAGE_ICON />
                    </TraceIcon>
                    <TraceTitle>"Installed @tanstack/react-table"</TraceTitle>
                    <TraceDescription>"6.1s"</TraceDescription>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::FILE_CODE_ICON />
                            </TraceIcon>
                            <TraceTitle>"Wrote " {created} " files, kept " {FILES.len() - created}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{FILES.map(file).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::PALETTE_ICON />
                            </TraceIcon>
                            <TraceTitle>"Updated app/globals.css"</TraceTitle>
                            <TraceDescription>"+3"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock
                            code=CSS
                            language="css"
                            diff=CodeBlockDiffSpec { added: "2-4".into(), ..Default::default() }
                            label="Changes to app/globals.css"
                        />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        </div>
    }
}
