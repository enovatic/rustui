use leptos::html::P;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const CLAUSES: [(u32, &str, &str); 4] = [
    (2, "Scope of work", "Design and build of the marketing site, 6 templates."),
    (3, "Payment terms", "Invoiced monthly in arrears, due within 30 days."),
    (4, "Ownership", "Source files transfer to the client on final payment."),
    (5, "Termination", "Either party, with 30 days written notice."),
];

#[component]
pub fn CSignaturePad10() -> impl IntoView {
    let initialed = RwSignal::new([false; CLAUSES.len()]);
    let submitted = RwSignal::new(false);
    let count = Memo::new(move |_| initialed.get().into_iter().filter(|done| *done).count());
    let complete = move || count.get() == CLAUSES.len();

    let sent = NodeRef::<P>::new();
    Effect::new(move |_| {
        if let Some(sent) = sent.get() {
            let _ = sent.focus();
        }
    });

    let clause = move |(index, (number, title, description)): (usize, (u32, &'static str, &'static str))| {
        let done = Memo::new(move |_| initialed.get()[index]);
        let on_change = move |strokes: Vec<SignaturePadStroke>| {
            initialed.update(|initialed| initialed[index] = !strokes.is_empty());
        };
        let icon = move || {
            if done.get() {
                view! { <Icon icon=lucide::CIRCLE_CHECK_ICON class="text-success" /> }
            } else {
                view! { <Icon icon=lucide::CIRCLE_DASHED_ICON class="text-muted-foreground" /> }
            }
        };
        view! {
            <Item variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia variant=ItemMediaVariant::Icon attr:aria-hidden="true">
                    {icon}
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>
                        {number} ". " {title}
                        {move || done.get().then(|| view! { <span class="sr-only">", initialed"</span> })}
                    </ItemTitle>
                    <ItemDescription>{description}</ItemDescription>
                </ItemContent>
                <ItemActions>
                    // Initials are small, so the line range is narrower too.
                    <SignaturePad
                        min_width=0.6
                        max_width=2.4
                        read_only=submitted
                        class="w-28"
                        on_value_change=on_change
                    >
                        <SignaturePadArea
                            variant=SignaturePadAreaVariant::Muted
                            label=format!("Initials for {title}")
                            class="h-14"
                        >
                            <SignaturePadPlaceholder>"Initials"</SignaturePadPlaceholder>
                            <Show when=move || done.get() && !submitted.get()>
                                <SignaturePadControls class="end-1 top-1">
                                    <SignaturePadClear variant=ButtonVariant::Ghost size=ButtonSize::IconXs />
                                </SignaturePadControls>
                            </Show>
                        </SignaturePadArea>
                    </SignaturePad>
                </ItemActions>
            </Item>
        }
    };

    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-3">
            <div class="flex items-start justify-between gap-4">
                <div class="flex flex-col gap-0.5">
                    <p class="text-sm font-medium">"Initial each clause"</p>
                    <p class="text-muted-foreground text-xs">"Your initials confirm you have read the section."</p>
                </div>
                <Badge variant=Signal::derive(move || {
                    if complete() { BadgeVariant::SuccessLight } else { BadgeVariant::Secondary }
                })>{count} " of " {CLAUSES.len()} " initialed"</Badge>
            </div>
            <ItemGroup>{CLAUSES.into_iter().enumerate().map(clause).collect_view()}</ItemGroup>
            {move || {
                if submitted.get() {
                    view! {
                        <p
                            node_ref=sent
                            tabindex="-1"
                            role="status"
                            class="self-end text-sm font-medium outline-none"
                        >
                            "Initials submitted"
                        </p>
                    }
                        .into_any()
                } else {
                    view! {
                        <Button
                            disabled=Signal::derive(move || !complete())
                            on:click=move |_| submitted.set(true)
                            class="self-end"
                        >
                            "Submit initials"
                        </Button>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
