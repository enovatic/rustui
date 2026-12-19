use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const MAX_FILES: usize = 3;
const MAX_SIZE: f64 = 2.0 * 1024.0 * 1024.0;

#[component]
fn Thumbnail(file: FileWithPreview) -> impl IntoView {
    let name = file.file.name();
    let title = format!("{name} ({})", format_bytes(file.file.size()));
    match file.preview.filter(|_| file.file.is_image()) {
        Some(src) => {
            view! { <img src=src alt=name class="h-12 w-12 rounded-lg border object-cover" title=title /> }.into_any()
        }
        None => view! {
            <div class="bg-muted flex h-12 w-12 items-center justify-center rounded-lg border" title=title>
                <Icon icon=lucide::FILE_ICON class="text-muted-foreground h-5 w-5" />
            </div>
        }
        .into_any(),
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
pub fn CFileUpload3() -> impl IntoView {
    let upload = use_file_upload(FileUploadOptions {
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        accept: "image/*".to_string(),
        multiple: true,
        ..Default::default()
    });
    let count = Memo::new(move |_| upload.files().len());
    let hint = move || {
        view! {
            <p class="text-muted-foreground text-sm">
                "Drop files here or click to browse (max " {MAX_FILES} " files)"
            </p>
        }
    };
    view! {
        <div class="w-full max-w-lg">
            <div
                class=move || {
                    cn!(
                        "border-border rounded-lg flex items-center gap-3 border border-dashed p-4 transition-colors",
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

                <Button
                    on:click=move |_| upload.open_file_dialog()
                    size=ButtonSize::Sm
                    class=Signal::derive(move || {
                        if upload.is_dragging() { "animate-bounce".to_string() } else { String::new() }
                    })
                >
                    <Icon icon=lucide::PLUS_ICON class="h-4 w-4" />
                    "Add files"
                </Button>

                <div class="flex flex-1 items-center gap-2">
                    <Show when=move || { count.get() > 0 } fallback=hint>
                        <For each=move || upload.files() key=|file| file.id.clone() let:file>
                            <div class="group/item relative shrink-0">
                                <Thumbnail file=file.clone() />
                                <Button
                                    on:click=move |_| upload.remove_file(&file.id)
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Icon
                                    class="absolute -end-2 -top-2 size-5 rounded-full opacity-0 shadow-md transition-opacity group-hover/item:opacity-100"
                                >
                                    <Icon icon=lucide::XICON class="size-3" />
                                </Button>
                            </div>
                        </For>
                    </Show>
                </div>

                <Show when=move || { count.get() > 0 }>
                    <div class="text-muted-foreground shrink-0 text-xs">{move || count.get()} "/" {MAX_FILES}</div>
                </Show>
            </div>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />
        </div>
    }
}
