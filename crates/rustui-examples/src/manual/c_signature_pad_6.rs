use leptos::prelude::*;
use rustui::*;

const TYPED: &str = "c-signature-pad-6-typed";

#[component]
pub fn CSignaturePad6() -> impl IntoView {
    let mode = RwSignal::new("draw".to_string());
    let strokes = RwSignal::new(Vec::<SignaturePadStroke>::new());
    let typed = RwSignal::new(String::new());
    let adopted = RwSignal::new(None::<String>);
    let name = Memo::new(move |_| typed.read().trim().to_string());

    // Typing is the keyboard and screen reader route to the same outcome.
    let ready = move || {
        if mode.read().as_str() == "draw" { !strokes.read().is_empty() } else { name.read().chars().count() > 1 }
    };
    let on_draw = move |next| {
        strokes.set(next);
        adopted.set(None);
    };
    let on_type = move |ev| {
        typed.set(event_target_value(&ev));
        adopted.set(None);
    };

    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-4">
            <Tabs value=mode on_value_change=move |next| mode.set(next)>
                <TabsList>
                    <TabsTrigger value="draw">"Draw"</TabsTrigger>
                    <TabsTrigger value="type">"Type"</TabsTrigger>
                </TabsList>
                <TabsContent value="draw">
                    <SignaturePad value=strokes on_value_change=on_draw>
                        <SignaturePadArea class="h-40">
                            <SignaturePadGuide />
                            <SignaturePadPlaceholder />
                            <SignaturePadControls position=SignaturePadControlsPosition::TopEnd>
                                <SignaturePadClear variant=ButtonVariant::Ghost />
                            </SignaturePadControls>
                        </SignaturePadArea>
                    </SignaturePad>
                </TabsContent>
                <TabsContent value="type">
                    <div class="flex flex-col gap-3">
                        <Field>
                            <FieldLabel html_for=TYPED>"Full name"</FieldLabel>
                            <Input
                                attr:id=TYPED
                                attr:value=typed.get_untracked()
                                prop:value=typed
                                on:input=on_type
                                attr:autocomplete="name"
                                attr:placeholder="Maya Chen"
                            />
                        </Field>
                        // A visual echo of the input, so it stays out of the reading order.
                        <p
                            aria-hidden="true"
                            class="flex h-20 items-center justify-center border-b border-dashed px-4"
                        >
                            {move || {
                                if name.read().is_empty() {
                                    view! {
                                        <span class="text-muted-foreground text-sm">
                                            "Your typed signature appears here"
                                        </span>
                                    }
                                        .into_any()
                                } else {
                                    view! { <span class="truncate font-serif text-3xl italic">{name}</span> }
                                        .into_any()
                                }
                            }}
                        </p>
                    </div>
                </TabsContent>
            </Tabs>
            <div class="flex items-center gap-3">
                <Button
                    disabled=Signal::derive(move || !ready())
                    on:click=move |_| adopted.set(Some(mode.get()))
                >
                    "Adopt and sign"
                </Button>
                <div role="status">
                    {move || {
                        adopted
                            .get()
                            .map(|mode| {
                                let how = if mode == "draw" { "Drawn" } else { "Typed" };
                                view! {
                                    <Badge variant=BadgeVariant::SuccessLight>{how} " signature adopted"</Badge>
                                }
                            })
                    }}
                </div>
            </div>
        </div>
    }
}
