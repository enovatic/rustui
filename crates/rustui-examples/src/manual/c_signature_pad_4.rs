use js_sys::{Date, JSON};
use leptos::html::P;
use leptos::leptos_dom::helpers::{AnimationFrameRequestHandle, request_animation_frame_with_handle};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlAnchorElement;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Ink {
    label: &'static str,
    /// `None` follows the theme's text color, so it stays legible in dark mode.
    color: Option<&'static str>,
    swatch: &'static str,
}

const INKS: [Ink; 3] = [
    Ink { label: "Default", color: None, swatch: "bg-foreground" },
    Ink { label: "Blue", color: Some("#2563eb"), swatch: "bg-blue-600" },
    Ink { label: "Green", color: Some("#059669"), swatch: "bg-emerald-600" },
];

#[derive(Clone, Copy, PartialEq)]
struct Weight {
    label: &'static str,
    min: f64,
    max: f64,
    sample: f64,
}

const WEIGHTS: [Weight; 3] = [
    Weight { label: "Fine", min: 0.5, max: 1.8, sample: 1.0 },
    Weight { label: "Medium", min: 0.8, max: 3.2, sample: 1.75 },
    Weight { label: "Bold", min: 1.6, max: 5.5, sample: 2.75 },
];

#[component]
fn Swatch(#[prop(into)] class: Signal<&'static str>) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class=move || cn!("ring-foreground/15 size-3.5 shrink-0 rounded-full ring-1 ring-inset", class.get())
        />
    }
}

#[component]
fn Stroke(#[prop(into)] width: Signal<f64>) -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            viewBox="0 0 24 12"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-width=move || width.get().to_string()
            class="w-5 shrink-0"
            inner_html=r#"<path d="M2 8c3-5 6-5 9-1s7 4 11-3"></path>"#
        />
    }
}

fn download(href: &str, name: &str) {
    if let Ok(link) = document().create_element("a") {
        let link: HtmlAnchorElement = link.unchecked_into();
        link.set_href(href);
        link.set_download(name);
        link.click();
    }
}

/// First `count` points of the drawing.
fn first_points(strokes: &[SignaturePadStroke], count: usize) -> Vec<SignaturePadStroke> {
    let mut left = count;
    let mut partial = Vec::new();
    for stroke in strokes {
        if left == 0 {
            break;
        }
        let points = stroke.points.iter().take(left).copied().collect();
        partial.push(SignaturePadStroke { points, color: stroke.color.clone() });
        left = left.saturating_sub(stroke.points.len());
    }
    partial
}

fn now() -> String {
    let options = JSON::parse(r#"{ "dateStyle": "medium", "timeStyle": "short" }"#).unwrap_or_default();
    Date::new_0().to_locale_string("en-US", &options).into()
}

#[component]
pub fn CSignaturePad4() -> impl IntoView {
    let ink = RwSignal::new(INKS[0]);
    let weight = RwSignal::new(WEIGHTS[1]);
    let strokes = RwSignal::new(Vec::<SignaturePadStroke>::new());
    // While set, the pad shows this partial copy instead of the real value.
    let replay = RwSignal::new(None::<Vec<SignaturePadStroke>>);
    let signed_at = RwSignal::new(None::<String>);
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let pad = SignaturePadApi::new();

    on_cleanup(move || {
        if let Some(frame) = frame.try_get_value().flatten() {
            frame.cancel();
        }
    });

    fn step(
        shown: usize,
        per_frame: usize,
        strokes: RwSignal<Vec<SignaturePadStroke>>,
        replay: RwSignal<Option<Vec<SignaturePadStroke>>>,
        frame: StoredValue<Option<AnimationFrameRequestHandle>>,
    ) {
        let next = move || {
            let shown = shown + per_frame;
            let drawing = strokes.get_untracked();
            if shown < drawing.iter().map(|stroke| stroke.points.len()).sum() {
                replay.set(Some(first_points(&drawing, shown)));
                step(shown, per_frame, strokes, replay, frame);
            } else {
                replay.set(None);
            }
        };
        frame.set_value(request_animation_frame_with_handle(next).ok());
    }
    let play_back = move |_| {
        let still = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten();
        if still.is_some_and(|query| query.matches()) {
            return;
        }
        let total = strokes.read_untracked().iter().map(|stroke| stroke.points.len()).sum::<usize>();
        step(0, total.div_ceil(80).max(2), strokes, replay, frame);
    };

    let locked = Memo::new(move |_| signed_at.read().is_some() || replay.read().is_some());
    let empty = Memo::new(move |_| strokes.read().is_empty());
    let replaying = Memo::new(move |_| replay.read().is_some());

    // Through the API, so a menu item outside the pad's parts can export it.
    // Paper-white PNG, so the file reads the same on any page.
    let save = move |format: SignaturePadFormat| {
        let png = format == SignaturePadFormat::Png;
        let options =
            SignaturePadExportOptions { background: png.then(|| "#ffffff".to_string()), ..Default::default() };
        let value = pad.serialize(format, &options);
        if !value.is_empty() {
            download(&value, if png { "signature.png" } else { "signature.svg" });
        }
    };

    let edit = move |_| {
        signed_at.set(None);
        request_animation_frame(move || pad.focus());
    };
    let signed = NodeRef::<P>::new();
    Effect::new(move |_| {
        if let Some(signed) = signed.get() {
            let _ = signed.focus();
        }
    });

    view! {
        <Card class="mx-auto w-full max-w-lg">
            <CardHeader>
                <CardTitle>"Statement of work"</CardTitle>
                <CardDescription>
                    <span class="flex items-center gap-2">
                        "Harbor & Pine Design"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" /> "SOW-2041"
                    </span>
                </CardDescription>
                <CardAction>
                    // Up here, away from Sign statement, so a double click on it
                    // cannot land on Edit and reopen what was just signed.
                    <div class="flex items-center gap-2">
                        <Show when=move || signed_at.read().is_some()>
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Xs on:click=edit>
                                "Edit"
                            </Button>
                        </Show>
                        <Badge variant=Signal::derive(move || {
                            if signed_at.read().is_some() {
                                BadgeVariant::SuccessLight
                            } else {
                                BadgeVariant::Secondary
                            }
                        })>{move || if signed_at.read().is_some() { "Signed" } else { "Draft" }}</Badge>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                // Replay swaps in a partial copy; read_only keeps a stray stroke
                // from landing in it and being committed as the real value.
                <SignaturePad
                    api=pad
                    value=Signal::derive(move || replay.get().unwrap_or_else(|| strokes.get()))
                    on_value_change=move |next| strokes.set(next)
                    color=Signal::derive(move || ink.get().color.map(str::to_string))
                    min_width=Signal::derive(move || weight.get().min)
                    max_width=Signal::derive(move || weight.get().max)
                    read_only=locked
                >
                    <SignaturePadArea label="Client signature" class="h-44">
                        // Raised off the edge so the name below the line has room.
                        <SignaturePadGuide class="bottom-11" />
                        <SignaturePadPlaceholder />
                        <p
                            aria-hidden="true"
                            class="text-muted-foreground pointer-events-none absolute start-6 bottom-4 text-xs"
                        >
                            "Daniel Reyes, Client"
                        </p>
                    </SignaturePadArea>
                    // One ghost row: each trigger shows its current choice and names
                    // it in the label, so the menus need no visible caption.
                    <div class="flex items-center gap-1 pt-1">
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                disabled=locked
                                render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)
                                    .attr("aria-label", Signal::derive(move || format!("Ink color, {}", ink.get().label)))
                            >
                                <Swatch class=Signal::derive(move || ink.get().swatch) />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::Start>
                                <DropdownMenuGroup>
                                    <DropdownMenuLabel>"Ink color"</DropdownMenuLabel>
                                    <DropdownMenuRadioGroup
                                        value=Signal::derive(move || ink.get().label.to_string())
                                        on_value_change=move |value: String| {
                                            if let Some(option) = INKS.into_iter().find(|item| item.label == value) {
                                                ink.set(option);
                                            }
                                        }
                                    >
                                        // A radio menu stays open by default.
                                        {INKS
                                            .map(|option| {
                                                view! {
                                                    <DropdownMenuRadioItem value=option.label close_on_click=true>
                                                        <Swatch class=option.swatch />
                                                        {option.label}
                                                    </DropdownMenuRadioItem>
                                                }
                                            })
                                            .collect_view()}
                                    </DropdownMenuRadioGroup>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                disabled=locked
                                render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)
                                    .attr(
                                        "aria-label",
                                        Signal::derive(move || format!("Line weight, {}", weight.get().label)),
                                    )
                            >
                                <Stroke width=Signal::derive(move || weight.get().sample) />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::Start>
                                <DropdownMenuGroup>
                                    <DropdownMenuLabel>"Line weight"</DropdownMenuLabel>
                                    <DropdownMenuRadioGroup
                                        value=Signal::derive(move || weight.get().label.to_string())
                                        on_value_change=move |value: String| {
                                            if let Some(option) = WEIGHTS.into_iter().find(|item| item.label == value) {
                                                weight.set(option);
                                            }
                                        }
                                    >
                                        {WEIGHTS
                                            .map(|option| {
                                                view! {
                                                    <DropdownMenuRadioItem value=option.label close_on_click=true>
                                                        <Stroke width=option.sample />
                                                        {option.label}
                                                    </DropdownMenuRadioItem>
                                                }
                                            })
                                            .collect_view()}
                                    </DropdownMenuRadioGroup>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                        <Separator orientation=Orientation::Vertical class="mx-1 my-auto h-4" />
                        <SignaturePadUndo variant=ButtonVariant::Ghost />
                        <SignaturePadRedo variant=ButtonVariant::Ghost />
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Replay signature"
                            disabled=Signal::derive(move || empty.get() || locked.get())
                            on:click=play_back
                        >
                            <Icon icon=lucide::PLAY_ICON />
                        </Button>
                        <SignaturePadClear variant=ButtonVariant::Ghost />
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                disabled=Signal::derive(move || empty.get() || replaying.get())
                                render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)
                                    .attr("aria-label", "Download signature")
                                    .with_class("ms-auto")
                            >
                                <Icon icon=lucide::DOWNLOAD_ICON />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::End>
                                <DropdownMenuGroup>
                                    <DropdownMenuLabel>"Download as"</DropdownMenuLabel>
                                    <DropdownMenuItem on:click=move |_| save(SignaturePadFormat::Png)>
                                        <Icon icon=lucide::IMAGE_ICON />
                                        "PNG image"
                                    </DropdownMenuItem>
                                    <DropdownMenuItem on:click=move |_| save(SignaturePadFormat::Svg)>
                                        <Icon icon=lucide::PEN_TOOL_ICON />
                                        "SVG vector"
                                    </DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                </SignaturePad>
            </CardContent>
            <CardFooter>
                {move || match signed_at.get() {
                    Some(date) => {
                        view! {
                            <p
                                node_ref=signed
                                tabindex="-1"
                                role="status"
                                class="text-muted-foreground ms-auto flex items-center gap-1.5 text-sm outline-none"
                            >
                                <Icon icon=lucide::CIRCLE_CHECK_ICON class="text-success size-4" />
                                "Signed " {date}
                            </p>
                        }
                            .into_any()
                    }
                    None => {
                        view! {
                            <Button
                                class="ms-auto"
                                disabled=Signal::derive(move || empty.get() || replaying.get())
                                on:click=move |_| signed_at.set(Some(now()))
                            >
                                "Sign statement"
                            </Button>
                        }
                            .into_any()
                    }
                }}
            </CardFooter>
        </Card>
    }
}
