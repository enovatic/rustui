use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const RESPONSE: &str = r#"{
  "interval": "year",
  "plans": [
    {
      "id": "pro",
      "prices": {
        "month": { "priceId": "price_1Q8sZ7" },
        "year": { "priceId": "price_1Q8sZ9" }
      }
    },
    {
      "id": "team",
      "prices": {
        "month": { "priceId": "price_1Q8t02" }
      }
    }
  ]
}"#;

const FRAME: &str = "export function CheckoutButton({ plan }: Props) {
  const { interval } = useBilling()
  const price = plan.prices[interval]
  const priceId = price.priceId
  return <Button onClick={() => checkout(priceId)}>Upgrade</Button>
}";

const FRAMEWORK_FRAMES: [&str; 5] =
    ["renderWithHooks", "updateFunctionComponent", "beginWork", "performUnitOfWork", "workLoopSync"];

/// La réponse s'ouvre dans une fenêtre : elle est trop longue pour se déplier entre deux lignes.
#[component]
fn Request() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::GLOBE_ICON />
                    </TraceIcon>
                    <TraceTitle>"GET /api/plans?interval=year, 200"</TraceTitle>
                    <TraceDescription>"14:31:05.611"</TraceDescription>
                    <TraceIcon>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                    </TraceIcon>
                </TraceLine>
            </DialogTrigger>
            <DialogContent class="sm:max-w-md">
                <DialogHeader>
                    <DialogTitle>"GET /api/plans?interval=year"</DialogTitle>
                    <DialogDescription>"200 in 209 ms. The team plan has no yearly price."</DialogDescription>
                </DialogHeader>
                <CodeBlock
                    code=RESPONSE
                    language="json"
                    highlighted_lines=CodeBlockLineSpec::from("13-15")
                    label="Response body"
                />
            </DialogContent>
        </Dialog>
    }
}

#[component]
fn StackTrace() -> impl IntoView {
    let frame = |name: &'static str| {
        view! {
            <TraceLine>
                <TraceTitle>
                    <code class="text-xs">{name}</code>
                </TraceTitle>
            </TraceLine>
        }
    };
    view! {
        <Trace>
            <TraceCollapsible default_open=true>
                <TraceCollapsibleTrigger>
                    <TraceLine status=TraceLineStatus::Error>
                        <TraceTitle>
                            <code class="text-xs">"CheckoutButton"</code>
                        </TraceTitle>
                        <TraceDescription>
                            <code class="text-xs">"checkout-button.tsx:14:25"</code>
                        </TraceDescription>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock
                        code=FRAME
                        language="tsx"
                        show_line_numbers=true
                        start_line=11
                        line_levels=CodeBlockLevelSpec { error: [4].into(), ..Default::default() }
                        label="checkout-button.tsx around line 14"
                    />
                </TraceCollapsibleContent>
            </TraceCollapsible>
            <TraceCollapsible>
                <TraceCollapsibleTrigger>
                    <TraceLine>
                        <TraceTitle>{FRAMEWORK_FRAMES.len()} " frames in react-dom"</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{FRAMEWORK_FRAMES.map(frame).collect_view()}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        </Trace>
    }
}

#[component]
pub fn CTrace11() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceTitle>"Breadcrumbs"</TraceTitle>
                            <TraceDescription>"4 events"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            <TraceLine>
                                <TraceIcon>
                                    <Icon icon=lucide::NAVIGATION_ICON />
                                </TraceIcon>
                                <TraceTitle>"Navigated from / to /pricing"</TraceTitle>
                                <TraceDescription>"14:31:02.118"</TraceDescription>
                            </TraceLine>
                            <Request />
                            <TraceLine>
                                <TraceIcon>
                                    <Icon icon=lucide::MOUSE_POINTER2_ICON />
                                </TraceIcon>
                                <TraceTitle>"Clicked Upgrade on Team"</TraceTitle>
                                <TraceDescription>"14:31:09.023"</TraceDescription>
                            </TraceLine>
                            <TraceLine status=TraceLineStatus::Error>
                                <TraceIcon>
                                    <Icon icon=lucide::BUG_ICON />
                                </TraceIcon>
                                <TraceTitle>"Threw TypeError in CheckoutButton"</TraceTitle>
                                <TraceDescription>"14:31:09.024"</TraceDescription>
                            </TraceLine>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceTitle>"Stack trace"</TraceTitle>
                            <TraceDescription>"1 in app, 5 framework"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <StackTrace />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        </div>
    }
}
