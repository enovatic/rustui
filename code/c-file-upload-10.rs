use leptos::html::Img;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::f64::consts::PI;
use std::time::Duration;

const SIDE: u32 = 64;
const RADIUS: f64 = 28.0;
const STROKE: u32 = 4;

/// Circular progress bar, from 0 to 100.
#[component]
fn ProgressRing(
    #[prop(into)] value: Signal<f64>,
    class: &'static str,
    track_class: &'static str,
    bar_class: &'static str,
) -> impl IntoView {
    view! {
        <svg class=class viewBox=format!("0 0 {SIDE} {SIDE}")>
            <circle
                cx=SIDE / 2
                cy=SIDE / 2
                r=RADIUS
                fill="none"
                stroke="currentColor"
                stroke-width=STROKE
                class=track_class
            />
            <circle
                cx=SIDE / 2
                cy=SIDE / 2
                r=RADIUS
                fill="none"
                stroke="currentColor"
                stroke-width=STROKE
                stroke-dasharray=(2.0 * PI * RADIUS).to_string()
                stroke-dashoffset=move || (2.0 * PI * RADIUS * (1.0 - value.get() / 100.0)).to_string()
                class=bar_class
                stroke-linecap="round"
            />
        </svg>
    }
}

#[derive(Clone, Copy)]
struct CoverState {
    loading: RwSignal<bool>,
    uploading: RwSignal<bool>,
    progress: RwSignal<f64>,
    error: RwSignal<Option<&'static str>>,
}

impl CoverState {
    fn start(self) {
        self.error.set(None);
        self.uploading.set(true);
        self.progress.set(0.0);
        self.simulate_upload();
    }

    fn simulate_upload(self) {
        let step = move || {
            let Some(progress) = self.progress.try_get_untracked() else { return };
            if progress < 100.0 {
                self.progress.set((progress + js_sys::Math::random() * 10.0 + 5.0).min(100.0));
                return self.simulate_upload();
            }
            self.uploading.set(false);
            if js_sys::Math::random() < 0.1 {
                self.error.set(Some("Upload failed. Please try again."));
                self.progress.set(0.0);
            }
        };
        set_timeout(step, Duration::from_millis(200));
    }
}

#[component]
fn UploadAlert(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Destructive class="mt-5">
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>{title}</AlertTitle>
            <AlertDescription>{children()}</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CFileUpload10() -> impl IntoView {
    let cover = RwSignal::new(Some("https://picsum.photos/1000/800?grayscale&random=3".to_string()));
    let state = CoverState {
        loading: RwSignal::new(true),
        uploading: RwSignal::new(false),
        progress: RwSignal::new(0.0),
        error: RwSignal::new(None),
    };
    let upload = use_file_upload(FileUploadOptions {
        max_size: Some(5.0 * 1024.0 * 1024.0),
        accept: "image/*".to_string(),
        on_files_change: Some(Callback::new(move |files: Vec<FileWithPreview>| {
            if let Some(file) = files.into_iter().next() {
                state.loading.set(true);
                cover.set(file.preview);
                state.start();
            }
        })),
        ..Default::default()
    });
    let remove = move |_| {
        cover.set(None);
        state.loading.set(false);
        state.uploading.set(false);
        state.progress.set(0.0);
        state.error.set(None);
    };
    let has_image = Memo::new(move |_| cover.read().is_some());
    let image = NodeRef::<Img>::new();
    // Server-rendered images can finish loading before this code runs.
    Effect::new(move |_| {
        if image.get().is_some_and(|image| image.complete() && image.natural_width() > 0) {
            state.loading.set(false);
        }
    });
    let empty = move || {
        view! {
            <div
                class="flex aspect-21/9 w-full cursor-pointer flex-col items-center justify-center gap-4 p-8 text-center"
                on:click=move |_| upload.open_file_dialog()
            >
                <div class="bg-primary/10 rounded-full p-4">
                    <Icon icon=lucide::CLOUD_UPLOAD_ICON class="text-primary size-8" />
                </div>

                <div class="space-y-2">
                    <h3 class="text-lg font-semibold">"Upload Cover Image"</h3>
                    <p class="text-muted-foreground text-sm">"Drag and drop an image here, or click to browse"</p>
                    <p class="text-muted-foreground text-xs">"Recommended size: 1200x514px • Max size: 5MB"</p>
                </div>

                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                    <Icon icon=lucide::IMAGE_ICON />
                    "Browse Files"
                </Button>
            </div>
        }
    };
    view! {
        <div class="w-full space-y-4">
            <div
                class=move || {
                    cn!(
                        "group border-border rounded-xl relative overflow-hidden border transition-all duration-200",
                        if upload.is_dragging() {
                            "border-primary bg-primary/5 border-dashed"
                        } else if has_image.get() {
                            "border-border bg-background hover:border-primary/50"
                        } else {
                            "border-muted-foreground/25 bg-muted/30 hover:border-primary hover:bg-primary/5 border-dashed"
                        }
                    )
                }
                {..upload.drop_props()}
            >
                <input {..upload.input_props()} class="sr-only" />

                <Show when=move || has_image.get() fallback=empty>
                    <div class="relative aspect-21/9 w-full">
                        <Show when=move || state.loading.get()>
                            <div class="bg-muted absolute inset-0 flex animate-pulse items-center justify-center">
                                <div class="text-muted-foreground flex flex-col items-center gap-2">
                                    <Icon icon=lucide::IMAGE_ICON class="size-5" />
                                    <span class="text-sm">"Loading image..."</span>
                                </div>
                            </div>
                        </Show>

                        <img
                            node_ref=image
                            src=move || cover.get()
                            alt="Cover"
                            class=move || {
                                cn!(
                                    "h-full w-full object-cover transition-opacity duration-300",
                                    if state.loading.get() { "opacity-0" } else { "opacity-100" }
                                )
                            }
                            on:load=move |_| state.loading.set(false)
                            on:error=move |_| state.loading.set(false)
                        />

                        <div class="absolute inset-0 bg-black/0 transition-all duration-200 group-hover:bg-black/40"></div>

                        <div class="absolute inset-0 flex items-center justify-center opacity-0 transition-opacity duration-200 group-hover:opacity-100">
                            <div class="flex gap-2">
                                <Button
                                    on:click=move |_| upload.open_file_dialog()
                                    size=ButtonSize::Sm
                                    variant=ButtonVariant::Outline
                                >
                                    <Icon icon=lucide::UPLOAD_ICON />
                                    "Change Cover"
                                </Button>
                                <Button on:click=remove size=ButtonSize::Sm>
                                    <Icon icon=lucide::XICON />
                                    "Remove"
                                </Button>
                            </div>
                        </div>

                        <Show when=move || state.uploading.get()>
                            <div class="absolute inset-0 flex items-center justify-center bg-black/40">
                                <div class="relative">
                                    <ProgressRing
                                        value=state.progress
                                        class="size-16 -rotate-90"
                                        track_class="text-white/20"
                                        bar_class="text-white transition-all duration-300"
                                    />
                                    <div class="absolute inset-0 flex items-center justify-center">
                                        <span class="text-sm font-medium text-white">
                                            {move || state.progress.get().round()} "%"
                                        </span>
                                    </div>
                                </div>
                            </div>
                        </Show>
                    </div>
                </Show>
            </div>

            <Show when=move || !upload.errors().is_empty()>
                <UploadAlert title="File upload error(s)">
                    {move || {
                        upload.errors().into_iter().map(|error| view! { <p class="last:mb-0">{error}</p> }).collect_view()
                    }}
                </UploadAlert>
            </Show>

            <Show when=move || state.error.read().is_some()>
                <UploadAlert title="Upload failed">
                    <p>{move || state.error.get()}</p>
                    <Button on:click=move |_| state.start() size=ButtonSize::Sm>
                        "Retry Upload"
                    </Button>
                </UploadAlert>
            </Show>

            <div class="bg-muted/50 rounded-lg p-4">
                <h4 class="mb-2 text-sm font-medium">"Cover Image Guidelines"</h4>
                <ul class="text-muted-foreground space-y-1 text-xs">
                    <li>"• Use high-quality images with good lighting and composition"</li>
                    <li>"• Recommended aspect ratio: 21:9 (ultrawide) for best results"</li>
                    <li>"• Avoid images with important content near the edges"</li>
                    <li>"• Supported formats: JPG, PNG, WebP"</li>
                </ul>
            </div>
        </div>
    }
}
