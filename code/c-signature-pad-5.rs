use leptos::prelude::*;
use rustui::*;

const FORMATS: [(SignaturePadFormat, &str, &str); 4] = [
    (SignaturePadFormat::Png, "PNG", "png"),
    (SignaturePadFormat::Jpeg, "JPEG", "jpg"),
    (SignaturePadFormat::Svg, "SVG", "svg"),
    (SignaturePadFormat::Json, "JSON", "json"),
];

#[derive(Clone)]
struct Export {
    format: SignaturePadFormat,
    label: &'static str,
    ext: &'static str,
    value: String,
    width: f64,
    height: f64,
}

impl Export {
    fn weight(&self) -> String {
        format!("{:.1}", self.value.len() as f64 / 1024.0)
    }

    fn is_image(&self) -> bool {
        self.format != SignaturePadFormat::Json
    }

    fn href(&self) -> String {
        if self.is_image() {
            return self.value.clone();
        }
        format!("data:application/json;charset=utf-8,{}", js_sys::encode_uri_component(&self.value))
    }
}

const PADDING: f64 = 16.0;

#[component]
pub fn CSignaturePad5() -> impl IntoView {
    let result = RwSignal::new(None::<Export>);
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-4">
            <SignaturePad on_value_change=move |_| result.set(None)>
                <SignaturePadArea class="h-44">
                    <SignaturePadGuide />
                    <SignaturePadPlaceholder />
                </SignaturePadArea>
                <div class="flex flex-wrap items-center gap-2">
                    <ButtonGroup attr:aria-label="Export format">
                        <ButtonGroupText>"Export"</ButtonGroupText>
                        {FORMATS
                            .map(|(format, label, ext)| {
                                // Paper-white, so the export reads the same in a dark UI.
                                let options = SignaturePadExportOptions {
                                    background: Some("#ffffff".to_string()),
                                    padding: PADDING,
                                    ..Default::default()
                                };
                                let show = move |(value, strokes): (String, Vec<SignaturePadStroke>)| {
                                    let bounds = signature_pad_bounds(&strokes);
                                    let (width, height) = bounds.map_or((0.0, 0.0), |b| (b.width, b.height));
                                    result
                                        .set(
                                            Some(Export {
                                                format,
                                                label,
                                                ext,
                                                value,
                                                width: (width + PADDING * 2.0).ceil(),
                                                height: (height + PADDING * 2.0).ceil(),
                                            }),
                                        );
                                };
                                view! {
                                    <SignaturePadSave format=format options=options size=ButtonSize::Sm on_save=show>
                                        {label}
                                    </SignaturePadSave>
                                }
                            })
                            .collect_view()}
                    </ButtonGroup>
                    <SignaturePadClear variant=ButtonVariant::Ghost size=ButtonSize::Sm class="ms-auto">
                        "Clear"
                    </SignaturePadClear>
                </div>
            </SignaturePad>
            <p role="status" class="sr-only">
                {move || result.get().map(|result| format!("{} ready, {} KB", result.label, result.weight()))}
            </p>
            {move || {
                result
                    .get()
                    .map(|result| {
                        view! {
                            <Frame spacing=FrameSpacing::Sm>
                                <FramePanel>
                                    <div class="flex flex-col gap-3">
                                        <div class="flex items-center gap-2 text-sm">
                                            <span class="font-medium">{result.label}</span>
                                            <span
                                                aria-hidden="true"
                                                class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"
                                            />
                                            <span class="text-muted-foreground">{result.weight()} " KB"</span>
                                            <a
                                                href=result.href()
                                                download=format!("signature.{}", result.ext)
                                                class=cn!(
                                                    button_variants(Some(ButtonVariant::Outline), Some(ButtonSize::Xs)),
                                                    "ms-auto"
                                                )
                                            >
                                                "Download"
                                            </a>
                                        </div>
                                        {if result.is_image() {
                                            view! {
                                                <img
                                                    src=result.value
                                                    alt=format!("Signature exported as {}", result.label)
                                                    width=result.width.to_string()
                                                    height=result.height.to_string()
                                                    class="max-h-32 w-auto self-start"
                                                />
                                            }
                                                .into_any()
                                        } else {
                                            view! {
                                                <p class="text-muted-foreground line-clamp-3 font-mono text-xs break-all">
                                                    {result.value}
                                                </p>
                                            }
                                                .into_any()
                                        }}
                                    </div>
                                </FramePanel>
                            </Frame>
                        }
                    })
            }}
        </div>
    }
}
