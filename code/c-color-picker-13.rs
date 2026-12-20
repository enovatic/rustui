use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// WCAG 2.2 thresholds: 4.5 and 7 for body text, 3 for large text.
const CHECKS: [(&str, &str, f64); 3] = [("AA", "Body", 4.5), ("AAA", "Body", 7.0), ("AA", "Large", 3.0)];

#[component]
pub fn CColorPicker13() -> impl IntoView {
    let text = RwSignal::new(Some("#1e3a8a".to_string()));
    let background = RwSignal::new(Some("#dbeafe".to_string()));
    let ratio = Memo::new(move |_| {
        let text = text.get().as_deref().and_then(parse_color)?;
        let background = background.get().as_deref().and_then(parse_color)?;
        Some(get_contrast_ratio(&text, &background))
    });
    let swap = move |_| {
        let (from, to) = (text.get_untracked(), background.get_untracked());
        text.set(to);
        background.set(from);
    };
    let check = move |(level, size, min): (&'static str, &'static str, f64)| {
        let pass = Memo::new(move |_| ratio.get().is_some_and(|ratio| ratio >= min));
        let variant = move || if pass.get() { BadgeVariant::SuccessLight } else { BadgeVariant::DestructiveLight };
        view! {
            <li class="flex items-center gap-2 text-xs">
                <span class="text-muted-foreground">{size} " " {level}</span>
                <Badge variant=Signal::derive(variant)>{move || if pass.get() { "Pass" } else { "Fail" }}</Badge>
            </li>
        }
    };
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Contrast checker"</CardTitle>
                <CardDescription>"WCAG ratios for a text and background pair."</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-5">
                    <Frame>
                        <FramePanel
                            style:--frame-panel-bg=move || background.get()
                            style:color=move || text.get()
                        >
                            <div class="flex flex-col gap-1">
                                <p class="text-lg font-semibold">"Quarterly report is ready"</p>
                                <p class="text-sm">"Revenue grew 18% on the quarter, led by self-serve plans."</p>
                            </div>
                        </FramePanel>
                    </Frame>
                    <div class="flex items-end gap-2">
                        <Field class="min-w-0 flex-1">
                            <FieldLabel attr:id="contrast-text-label" html_for="contrast-text">
                                "Text"
                            </FieldLabel>
                            <ColorPicker
                                id="contrast-text"
                                value=text
                                on_value_change=move |next| text.set(next)
                                labelled_by="contrast-text-label"
                            />
                        </Field>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Icon
                            attr:aria-label="Swap text and background"
                            on:click=swap
                        >
                            <Icon icon=lucide::ARROW_LEFT_RIGHT_ICON />
                        </Button>
                        <Field class="min-w-0 flex-1">
                            <FieldLabel attr:id="contrast-background-label" html_for="contrast-background">
                                "Background"
                            </FieldLabel>
                            <ColorPicker
                                id="contrast-background"
                                value=background
                                on_value_change=move |next| background.set(next)
                                labelled_by="contrast-background-label"
                            />
                        </Field>
                    </div>
                    <div class="flex items-center justify-between gap-4">
                        <div role="status">
                            <p class="text-3xl font-semibold tabular-nums">
                                {move || ratio.get().map_or_else(|| "None".to_string(), |ratio| format!("{ratio:.2}:1"))}
                            </p>
                            <p class="text-muted-foreground text-xs">"Contrast ratio"</p>
                        </div>
                        <ul class="flex flex-col items-end gap-1.5">{CHECKS.map(check).collect_view()}</ul>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
