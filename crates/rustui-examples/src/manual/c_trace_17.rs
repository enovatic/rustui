use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

struct Finding {
    icon: IconData,
    title: &'static str,
    /// Intitulé une fois la correction appliquée.
    fixed: &'static str,
    file: &'static str,
    line: usize,
    explanation: &'static str,
    code: &'static str,
    /// Ligne de `code` dont parle le commentaire.
    focus: usize,
    suggestion: &'static str,
    added: &'static [usize],
    removed: &'static [usize],
}

static FINDINGS: [Finding; 2] = [
    Finding {
        icon: lucide::BUG_ICON,
        title: "Null user in getInvoice",
        fixed: "Guarded the null user",
        file: "lib/billing/invoice.ts",
        line: 42,
        explanation: "getUser returns null for a deleted account, and the export job runs for those too.",
        code: "const user = await getUser(userId)
return user.invoices.find((i) => i.id === id)",
        focus: 2,
        suggestion: r#"const user = await getUser(userId)
if (!user) throw new NotFoundError("user")
return user.invoices.find((i) => i.id === id)"#,
        added: &[2],
        removed: &[],
    },
    Finding {
        icon: lucide::LOCK_ICON,
        title: "Password in the error log",
        fixed: "Dropped the password from the log",
        file: "lib/auth/login.ts",
        line: 17,
        explanation: "Log lines are shipped to a third party and kept for 30 days.",
        code: r#"logger.error("login failed", { email, password })"#,
        focus: 1,
        suggestion: r#"logger.error("login failed", { email, password })
logger.error("login failed", { email })"#,
        added: &[2],
        removed: &[1],
    },
];

#[derive(Clone, Copy, PartialEq)]
enum Resolution {
    Applied,
    Dismissed,
}

#[component]
pub fn CTrace17() -> impl IntoView {
    let open_at = RwSignal::new(None::<usize>);
    let resolved = RwSignal::new([None::<Resolution>; FINDINGS.len()]);
    let remaining = move || resolved.read().iter().filter(|resolution| resolution.is_none()).count();
    let row = move |(index, finding): (usize, &'static Finding)| {
        let resolution = move || resolved.read()[index];
        let resolve = move |resolution| {
            resolved.update(|resolved| resolved[index] = Some(resolution));
            open_at.set(None);
        };
        let icon = move || {
            if resolution() == Some(Resolution::Applied) { lucide::CIRCLE_CHECK_ICON } else { finding.icon }
        };
        let title = move || match resolution() {
            Some(Resolution::Applied) => finding.fixed.to_string(),
            Some(Resolution::Dismissed) => format!("Dismissed: {}", finding.title),
            None => finding.title.to_string(),
        };
        // En se fermant, le panneau rend le focus à sa ligne, qui dit alors ce qui a été décidé.
        view! {
            <Sheet
                open=Signal::derive(move || open_at.get() == Some(index))
                on_open_change=move |open: bool| open_at.set(open.then_some(index))
            >
                <SheetTrigger>
                    <TraceLine>
                        <TraceIcon>
                            <Icon icon=Signal::derive(icon) />
                        </TraceIcon>
                        <TraceTitle>{title}</TraceTitle>
                        <TraceDescription>{finding.file.rsplit('/').next()} ":" {finding.line}</TraceDescription>
                    </TraceLine>
                </SheetTrigger>
                <SheetContent class="sm:max-w-lg">
                    <SheetHeader>
                        <SheetTitle>{finding.title}</SheetTitle>
                        <SheetDescription>{finding.explanation}</SheetDescription>
                    </SheetHeader>
                    <div class="flex flex-col gap-3 px-4">
                        <CodeBlock
                            code=finding.code
                            language="typescript"
                            show_line_numbers=true
                            start_line=finding.line - finding.focus + 1
                            highlighted_lines=CodeBlockLineSpec::from([finding.focus])
                            label=format!("{} at line {}", finding.file, finding.line)
                        />
                        <p class="text-muted-foreground text-sm">"Suggested change"</p>
                        <CodeBlock
                            code=finding.suggestion
                            language="typescript"
                            diff=CodeBlockDiffSpec { added: finding.added.into(), removed: finding.removed.into() }
                            wrap=true
                            label="Suggested change"
                        />
                    </div>
                    <SheetFooter class="flex-row">
                        <Button on:click=move |_| resolve(Resolution::Applied)>"Apply suggestion"</Button>
                        <Button variant=ButtonVariant::Outline on:click=move |_| resolve(Resolution::Dismissed)>
                            "Dismiss"
                        </Button>
                    </SheetFooter>
                </SheetContent>
            </Sheet>
        }
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::GIT_PULL_REQUEST_ARROW_ICON />
                    </TraceIcon>
                    <TraceTitle>"Reviewed 6 changed files"</TraceTitle>
                    <TraceDescription>"+214 -38"</TraceDescription>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::MESSAGE_SQUARE_TEXT_ICON />
                            </TraceIcon>
                            <TraceTitle>"Left " {FINDINGS.len()} " comments"</TraceTitle>
                            <TraceDescription>{remaining} " open"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{FINDINGS.iter().enumerate().map(row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        </div>
    }
}
