use leptos::html::Img;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const MAX_FILES: usize = 10;
const MAX_SIZE: f64 = 5.0 * 1024.0 * 1024.0;

fn stored(number: u32, name: &str, size: f64) -> FileMetadata {
    FileMetadata {
        id: format!("default-{number}"),
        name: name.to_string(),
        size,
        mime: "image/png".to_string(),
        url: format!("https://picsum.photos/1000/800?random={number}"),
    }
}

/// Image hidden under a spinner until it has loaded.
#[component]
fn GalleryImage(src: String, alt: String) -> impl IntoView {
    let loaded = RwSignal::new(false);
    let image = NodeRef::<Img>::new();
    // Server-rendered images can finish loading before this code runs.
    Effect::new(move |_| {
        if image.get().is_some_and(|image| image.complete() && image.natural_width() > 0) {
            loaded.set(true);
        }
    });
    view! {
        <Show when=move || !loaded.get()>
            <div class="bg-muted/50 absolute inset-0 flex items-center justify-center rounded-lg border">
                <Spinner class="text-muted-foreground size-6" />
            </div>
        </Show>
        <img
            node_ref=image
            src=src
            alt=alt
            on:load=move |_| loaded.set(true)
            class=move || {
                cn!(
                    "h-full w-full rounded-lg border object-cover transition-all group-hover/item:scale-105",
                    if loaded.get() { "opacity-100" } else { "opacity-0" }
                )
            }
        />
    }
}

#[component]
fn GalleryItem(
    file: FileWithPreview,
    #[prop(into)] on_view: Callback<String>,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let name = file.file.name();
    let picture = match file.preview.clone().filter(|_| file.file.is_image()) {
        Some(src) => view! { <GalleryImage src=src alt=name.clone() /> }.into_any(),
        None => view! {
            <div class="bg-muted flex h-full w-full items-center justify-center rounded-lg border">
                <Icon icon=lucide::IMAGE_ICON class="text-muted-foreground h-8 w-8" />
            </div>
        }
        .into_any(),
    };
    let zoom = file.preview.clone().map(|src| {
        view! {
            <Button
                on:click=move |_| on_view.run(src.clone())
                variant=ButtonVariant::Secondary
                size=ButtonSize::Icon
                class="size-7"
            >
                <Icon icon=lucide::ZOOM_IN_ICON />
            </Button>
        }
    });
    view! {
        <div class="group/item relative aspect-square">
            {picture}
            <div class="absolute inset-0 flex items-center justify-center gap-2 bg-black/50 opacity-0 transition-opacity group-hover/item:opacity-100">
                {zoom}
                <Button
                    on:click=move |_| on_remove.run(())
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Icon
                    class="size-7"
                >
                    <Icon icon=lucide::XICON />
                </Button>
            </div>
            <div class="absolute right-0 bottom-0 left-0 rounded-b-lg bg-black/70 p-2 text-white opacity-0 transition-opacity group-hover:opacity-100">
                <p class="truncate text-xs font-medium">{name}</p>
                <p class="text-xs text-gray-300">{format_bytes(file.file.size())}</p>
            </div>
        </div>
    }
}

#[component]
fn UploadErrors(#[prop(into)] errors: Signal<Vec<String>>) -> impl IntoView {
    view! {
        <Show when=move || !errors.read().is_empty()>
            <Alert variant=AlertVariant::Destructive class="mt-5">
                <Icon icon=lucide::CIRCLE_ALERT_ICON />
                <AlertTitle>"File upload error(s)"</AlertTitle>
                <AlertDescription>
                    {move || errors.get().into_iter().map(|error| view! { <p class="last:mb-0">{error}</p> }).collect_view()}
                </AlertDescription>
            </Alert>
        </Show>
    }
}

#[component]
pub fn CFileUpload4() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let preview_loading = RwSignal::new(false);
    let upload = use_file_upload(FileUploadOptions {
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        accept: "image/*".to_string(),
        multiple: true,
        initial_files: vec![
            stored(1, "avatar-1.png", 44608.0),
            stored(2, "avatar-2.png", 42144.0),
            stored(3, "avatar-2.png", 42144.0),
        ],
        ..Default::default()
    });
    let count = Memo::new(move |_| upload.files().len());
    let total = move || format_bytes(upload.files().iter().map(|file| file.file.size()).sum());
    let open_preview = move |src: String| {
        selected.set(Some(src));
        preview_loading.set(true);
    };
    let enlarged = move || {
        selected.get().map(|src| {
            view! {
                <Show when=move || preview_loading.get()>
                    <div class="absolute inset-0 flex items-center justify-center">
                        <Spinner class="size-8 text-white" />
                    </div>
                </Show>
                <img
                    src=src
                    alt="Preview"
                    on:load=move |_| preview_loading.set(false)
                    class=move || {
                        cn!(
                            "h-full w-auto rounded-lg object-contain transition-opacity duration-300",
                            if preview_loading.get() { "opacity-0" } else { "opacity-100" }
                        )
                    }
                />
            }
        })
    };
    view! {
        <div class="w-full max-w-4xl">
            <div
                class=move || {
                    cn!(
                        "relative rounded-lg border border-dashed p-8 text-center transition-colors",
                        if upload.is_dragging() {
                            "border-primary bg-primary/5"
                        } else {
                            "border-muted-foreground/25 hover:border-muted-foreground/50"
                        }
                    )
                }
                {..upload.drop_props()}
            >
                <input {..upload.input_props()} class="sr-only" />

                <div class="flex flex-col items-center gap-4">
                    <div class=move || {
                        cn!(
                            "flex h-16 w-16 items-center justify-center rounded-full",
                            if upload.is_dragging() { "bg-primary/10" } else { "bg-muted" }
                        )
                    }>
                        <Icon
                            icon=lucide::IMAGE_ICON
                            class=Signal::derive(move || {
                                cn!("h-5 w-5", if upload.is_dragging() { "text-primary" } else { "text-muted-foreground" })
                            })
                        />
                    </div>

                    <div class="space-y-2">
                        <h3 class="text-lg font-semibold">"Upload images to gallery"</h3>
                        <p class="text-muted-foreground text-sm">"Drag and drop images here or click to browse"</p>
                        <p class="text-muted-foreground text-xs">
                            "PNG, JPG, GIF up to " {format_bytes(MAX_SIZE)} " each (max " {MAX_FILES} " " "files)"
                        </p>
                    </div>

                    <Button on:click=move |_| upload.open_file_dialog()>
                        <Icon icon=lucide::UPLOAD_ICON class="h-4 w-4" />
                        "Select images"
                    </Button>
                </div>
            </div>

            <Show when=move || { count.get() > 0 }>
                <div class="mt-6 flex items-center justify-between">
                    <div class="flex items-center gap-4">
                        <h4 class="text-sm font-medium">"Gallery (" {move || count.get()} "/" {MAX_FILES} ")"</h4>
                        <div class="text-muted-foreground text-xs">"Total:" " " {total}</div>
                    </div>
                    <Button
                        on:click=move |_| upload.clear_files()
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                    >
                        "Clear all"
                    </Button>
                </div>
            </Show>

            <Show when=move || { count.get() > 0 }>
                <div class="mt-4 grid grid-cols-2 gap-4 sm:grid-cols-3 md:grid-cols-4">
                    <For each=move || upload.files() key=|file| file.id.clone() let:file>
                        <GalleryItem
                            file=file.clone()
                            on_view=open_preview
                            on_remove=move |()| upload.remove_file(&file.id)
                        />
                    </For>
                </div>
            </Show>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />

            <Dialog
                open=Signal::derive(move || selected.read().is_some())
                on_open_change=move |open: bool| {
                    if !open {
                        selected.set(None);
                    }
                }
            >
                <DialogContent class="[&_[data-slot=dialog-close]]:text-muted-foreground [&_[data-slot=dialog-close]]:hover:text-foreground [&_[data-slot=dialog-close]]:bg-background w-full border-none bg-transparent p-0 shadow-none sm:max-w-xl [&_[data-slot=dialog-close]]:-end-7 [&_[data-slot=dialog-close]]:-top-7 [&_[data-slot=dialog-close]]:size-7 [&_[data-slot=dialog-close]]:rounded-full">
                    <DialogHeader class="sr-only">
                        <DialogTitle>"Image Preview"</DialogTitle>
                    </DialogHeader>
                    <div class="flex items-center justify-center">{enlarged}</div>
                </DialogContent>
            </Dialog>
        </div>
    }
}
