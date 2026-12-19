use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::f64::consts::PI;
use std::time::Duration;

const MAX_FILES: usize = 10;
const MAX_SIZE: f64 = 50.0 * 1024.0 * 1024.0;

const SIDE: u32 = 48;
const RADIUS: f64 = 20.0;
const STROKE: u32 = 3;

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Uploading,
    Completed,
    Failed,
}

/// File of the selection, with the state of its upload.
#[derive(Clone, PartialEq)]
struct UploadItem {
    file: FileWithPreview,
    progress: f64,
    status: Status,
}

fn stored(id: &str, name: &str, size: f64, mime: &str, url: &str) -> FileMetadata {
    FileMetadata { id: id.to_string(), name: name.to_string(), size, mime: mime.to_string(), url: url.to_string() }
}

/// Uploads that match a new selection: known files keep their state, new ones start from zero.
fn follow(known: &[UploadItem], files: Vec<FileWithPreview>) -> Vec<UploadItem> {
    let state = |file: &FileWithPreview| known.iter().find(|item| item.file.id == file.id);
    files
        .into_iter()
        .map(|file| match state(&file) {
            Some(&UploadItem { progress, status, .. }) => UploadItem { file, progress, status },
            None => UploadItem { file, progress: 0.0, status: Status::Uploading },
        })
        .collect()
}

#[component]
fn FileIcon(mime: String) -> impl IntoView {
    let has = |part: &str| mime.contains(part);
    let (icon, class) = if mime.starts_with("image/") {
        (lucide::IMAGE_ICON, "text-muted-foreground size-4")
    } else if mime.starts_with("video/") {
        (lucide::VIDEO_ICON, "")
    } else if mime.starts_with("audio/") {
        (lucide::HEADPHONES_ICON, "size-6")
    } else if has("pdf") || has("word") || has("doc") {
        (lucide::FILE_TEXT_ICON, "size-6")
    } else if has("excel") || has("sheet") {
        (lucide::FILE_SPREADSHEET_ICON, "size-6")
    } else if has("zip") || has("rar") {
        (lucide::FILE_ARCHIVE_ICON, "size-6")
    } else {
        (lucide::FILE_TEXT_ICON, "")
    };
    view! { <Icon icon=icon class=class /> }
}

/// One step of a simulated upload, which fails one time in ten when it ends.
fn advance(item: &mut UploadItem) {
    if item.status != Status::Uploading {
        return;
    }
    item.progress = (item.progress + js_sys::Math::random() * 20.0 + 5.0).min(100.0);
    if item.progress >= 100.0 {
        item.status = if js_sys::Math::random() < 0.1 { Status::Failed } else { Status::Completed };
    }
}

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

#[component]
fn UploadCard(
    file: FileWithPreview,
    #[prop(into)] state: Signal<(Status, f64)>,
    #[prop(into)] on_remove: Callback<()>,
    #[prop(into)] on_retry: Callback<()>,
) -> impl IntoView {
    let name = file.file.name();
    let mime = StoredValue::new(file.file.mime());
    let uploading = Memo::new(move |_| state.get().0 == Status::Uploading);
    let failed = Memo::new(move |_| state.get().0 == Status::Failed);
    let progress = Signal::derive(move || state.get().1);
    let area = match file.preview.clone().filter(|_| file.file.is_image()) {
        Some(src) => view! {
            <img src=src alt=name.clone() class="h-full w-full object-cover" />
            <Show when=move || uploading.get()>
                <div class="absolute inset-0 flex items-center justify-center bg-black/50">
                    <div class="relative">
                        <ProgressRing
                            value=progress
                            class="size-12 -rotate-90"
                            track_class="text-muted/60"
                            bar_class="text-white transition-all duration-300"
                        />
                    </div>
                </div>
            </Show>
        }
        .into_any(),
        None => {
            let idle = move || view! { <div class="text-4xl"><FileIcon mime=mime.get_value() /></div> };
            view! {
                <div class="text-muted-foreground/80 flex h-full items-center justify-center">
                    <Show when=move || uploading.get() fallback=idle>
                        <div class="relative">
                            <ProgressRing
                                value=progress
                                class="size-12 -rotate-90"
                                track_class="text-muted-foreground/20"
                                bar_class="text-primary transition-all duration-300"
                            />
                            <div class="absolute inset-0 flex items-center justify-center">
                                <FileIcon mime=mime.get_value() />
                            </div>
                        </div>
                    </Show>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class="group/item relative">
            <Button
                on:click=move |_| on_remove.run(())
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                class="absolute -end-2 -top-2 z-10 size-6 rounded-full opacity-0 transition-opacity group-hover/item:opacity-100 dark:bg-zinc-800 hover:dark:bg-zinc-700"
            >
                <Icon icon=lucide::XICON class="size-3.5" />
            </Button>

            <div class="bg-card rounded-lg relative overflow-hidden border transition-colors">
                <div class="bg-muted border-border relative aspect-square border-b">{area}</div>

                <div class="p-3">
                    <div class="space-y-1">
                        <p class="truncate text-sm font-medium">{name}</p>
                        <div class="relative flex items-center justify-between gap-2">
                            <span class="text-muted-foreground text-xs">{format_bytes(file.file.size())}</span>
                            <Show when=move || failed.get()>
                                <Tooltip>
                                    <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon)
                                        .with_class(
                                            "text-destructive hover:bg-destructive/10 hover:text-destructive absolute end-0 -top-1.25 size-6",
                                        )
                                        .on_click(move || on_retry.run(()))>
                                        <Icon icon=lucide::REFRESH_CW_ICON class="size-3 opacity-100" />
                                    </TooltipTrigger>
                                    <TooltipContent>"Upload failed. Retry"</TooltipContent>
                                </Tooltip>
                            </Show>
                        </div>
                    </div>
                </div>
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
pub fn CFileUpload9() -> impl IntoView {
    let defaults = vec![
        stored("default-card-1", "intro.zip", 252846.0, "application/zip", "/media/files/intro.zip"),
        stored(
            "default-card-2",
            "image-01.jpg",
            1536000.0,
            "image/jpeg",
            "https://picsum.photos/1000/800?grayscale&random=3",
        ),
        stored("default-card-3", "audio.mp3", 1536000.0, "audio/mpeg", "/media/files/audio.mp3"),
    ];
    let completed = |file: FileMetadata| UploadItem { file: file.into(), progress: 100.0, status: Status::Completed };
    let uploads = RwSignal::new(defaults.iter().cloned().map(completed).collect::<Vec<_>>());
    let upload = use_file_upload(FileUploadOptions {
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        multiple: true,
        initial_files: defaults,
        on_files_change: Some(Callback::new(move |files| uploads.update(|all| *all = follow(all, files)))),
        ..Default::default()
    });

    // Restarts after every change, and rests once nothing is uploading.
    Effect::new(move |_| {
        if uploads.read().iter().all(|item| item.status != Status::Uploading) {
            return;
        }
        let tick = move || uploads.update(|all| all.iter_mut().for_each(advance));
        if let Ok(timer) = set_interval_with_handle(tick, Duration::from_millis(500)) {
            on_cleanup(move || timer.clear());
        }
    });

    let retry = move |id: &str| {
        uploads.update(|all| {
            if let Some(item) = all.iter_mut().find(|item| item.file.id == id) {
                (item.progress, item.status) = (0.0, Status::Uploading);
            }
        });
    };
    let count = Memo::new(move |_| uploads.read().len());
    let card = move |item: UploadItem| {
        let id = StoredValue::new(item.file.id.clone());
        let last = (item.status, item.progress);
        let state = Memo::new(move |_| {
            let all = uploads.read();
            all.iter().find(|item| item.file.id == *id.read_value()).map_or(last, |item| (item.status, item.progress))
        });
        view! {
            <UploadCard
                file=item.file
                state=state
                on_remove=move |()| upload.remove_file(&id.read_value())
                on_retry=move |()| retry(&id.read_value())
            />
        }
    };
    view! {
        <div class="w-full space-y-4">
            <div
                class=move || {
                    cn!(
                        "rounded-lg relative border border-dashed p-6 text-center transition-colors",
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
                            "bg-muted flex h-12 w-12 items-center justify-center rounded-full transition-colors",
                            if upload.is_dragging() {
                                "border-primary bg-primary/10"
                            } else {
                                "border-muted-foreground/25"
                            }
                        )
                    }>
                        <Icon icon=lucide::UPLOAD_ICON class="text-muted-foreground h-5 w-5" />
                    </div>

                    <div class="space-y-2">
                        <p class="text-sm font-medium">
                            "Drop files here or" " "
                            <button
                                type="button"
                                on:click=move |_| upload.open_file_dialog()
                                class="text-primary cursor-pointer underline-offset-4 hover:underline"
                            >
                                "browse files"
                            </button>
                        </p>
                        <p class="text-muted-foreground text-xs">
                            "Maximum file size: " {format_bytes(MAX_SIZE)} " • Maximum files:" " " {MAX_FILES}
                        </p>
                    </div>
                </div>
            </div>

            <Show when=move || { count.get() > 0 }>
                <div class="space-y-4">
                    <div class="flex items-center justify-between">
                        <h3 class="text-sm font-medium">"Files (" {move || count.get()} ")"</h3>
                        <div class="flex gap-2">
                            <Button
                                on:click=move |_| upload.open_file_dialog()
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                            >
                                <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                                "Add files"
                            </Button>
                            <Button
                                on:click=move |_| upload.clear_files()
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                            >
                                <Icon icon=lucide::TRASH2_ICON />
                                "Remove all"
                            </Button>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 gap-4 sm:grid-cols-4 lg:grid-cols-6">
                        <For each=move || uploads.get() key=|item| item.file.id.clone() children=card />
                    </div>
                </div>
            </Show>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />
        </div>
    }
}
