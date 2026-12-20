use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::f64::consts::PI;
use std::time::Duration;

const MAX_FILES: usize = 10;
const MAX_SIZE: f64 = 50.0 * 1024.0 * 1024.0;

const SIDE: u32 = 32;
const RADIUS: f64 = 14.0;
const STROKE: u32 = 2;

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

fn file_icon(mime: &str) -> IconData {
    let has = |part: &str| mime.contains(part);
    if mime.starts_with("image/") {
        lucide::IMAGE_ICON
    } else if mime.starts_with("video/") {
        lucide::VIDEO_ICON
    } else if mime.starts_with("audio/") {
        lucide::HEADPHONES_ICON
    } else if has("pdf") || has("word") || has("doc") {
        lucide::FILE_TEXT_ICON
    } else if has("excel") || has("sheet") {
        lucide::FILE_SPREADSHEET_ICON
    } else if has("zip") || has("rar") {
        lucide::FILE_ARCHIVE_ICON
    } else {
        lucide::FILE_TEXT_ICON
    }
}

fn type_label(mime: &str) -> &'static str {
    let has = |part: &str| mime.contains(part);
    if mime.starts_with("image/") {
        "Image"
    } else if mime.starts_with("video/") {
        "Video"
    } else if mime.starts_with("audio/") {
        "Audio"
    } else if has("pdf") {
        "PDF"
    } else if has("word") || has("doc") {
        "Word"
    } else if has("excel") || has("sheet") {
        "Excel"
    } else if has("zip") || has("rar") {
        "Archive"
    } else if has("json") {
        "JSON"
    } else if has("text") {
        "Text"
    } else {
        "File"
    }
}

/// One step of a simulated upload, which fails one time in ten when it ends.
fn advance(item: &mut UploadItem) {
    if item.status != Status::Uploading {
        return;
    }
    item.progress = (item.progress + js_sys::Math::random() * 15.0 + 5.0).min(100.0);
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
fn UploadRow(
    file: FileWithPreview,
    #[prop(into)] state: Signal<(Status, f64)>,
    #[prop(into)] on_remove: Callback<()>,
    #[prop(into)] on_retry: Callback<()>,
) -> impl IntoView {
    let (name, size, mime) = (file.file.name(), file.file.size(), file.file.mime());
    let icon = file_icon(&mime);
    let status = Memo::new(move |_| state.get().0);
    let idle = move || {
        view! {
            <div class="flex size-8 items-center justify-center">
                <Icon icon=icon class="size-4" />
            </div>
        }
    };
    let remove = move || {
        view! {
            <Button
                on:click=move |_| on_remove.run(())
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="size-8"
            >
                <Icon icon=lucide::TRASH2_ICON class="size-3.5" />
            </Button>
        }
    };
    let download = file.preview.is_some().then(|| {
        view! {
            <Button size=ButtonSize::Icon variant=ButtonVariant::Ghost class="size-8">
                <Icon icon=lucide::DOWNLOAD_ICON class="size-3.5" />
            </Button>
        }
    });
    view! {
        <TableRow>
            <TableCell class="py-2 ps-1.5">
                <div class="flex items-center gap-1">
                    <div class="text-muted-foreground/80 relative flex size-8 shrink-0 items-center justify-center">
                        <Show when=move || status.get() == Status::Uploading fallback=idle>
                            <div class="relative">
                                <ProgressRing
                                    value=Signal::derive(move || state.get().1)
                                    class="size-8 -rotate-90"
                                    track_class="text-muted-foreground/20"
                                    bar_class="text-primary transition-all duration-300"
                                />
                                <div class="absolute inset-0 flex items-center justify-center">
                                    <Icon icon=icon class="size-4" />
                                </div>
                            </div>
                        </Show>
                    </div>
                    <p class="flex items-center gap-1 truncate text-sm font-medium">
                        {name}
                        <Show when=move || status.get() == Status::Failed>
                            <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>
                                "Error"
                            </Badge>
                        </Show>
                    </p>
                </div>
            </TableCell>
            <TableCell class="py-2">
                <Badge variant=BadgeVariant::Secondary class="text-xs">
                    {type_label(&mime)}
                </Badge>
            </TableCell>
            <TableCell class="text-muted-foreground py-2 text-sm">{format_bytes(size)}</TableCell>
            <TableCell class="py-2">
                <div class="flex items-center gap-1">
                    {download}
                    <Show when=move || status.get() == Status::Failed fallback=remove>
                        <Button
                            on:click=move |_| on_retry.run(())
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            class="text-destructive/80 hover:text-destructive size-8"
                        >
                            <Icon icon=lucide::REFRESH_CW_ICON class="size-3.5" />
                        </Button>
                    </Show>
                </div>
            </TableCell>
        </TableRow>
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
pub fn CFileUpload6() -> impl IntoView {
    let defaults = vec![
        stored("default-doc-1", "document.pdf", 529254.0, "application/pdf", "/media/files/document.pdf"),
        stored("default-doc-2", "intro.zip", 252846.0, "application/zip", "/media/files/intro.zip"),
        stored(
            "default-doc-3",
            "conclusion.xlsx",
            353126.0,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "/media/files/conclusion.xlsx",
        ),
        stored("default-doc-4", "package.json", 697.0, "application/json", "/media/files/package.json"),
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

    Effect::new(move |_| {
        let tick = move || {
            if uploads.read_untracked().iter().any(|item| item.status == Status::Uploading) {
                uploads.update(|all| all.iter_mut().for_each(advance));
            }
        };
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
    let row = move |item: UploadItem| {
        let id = StoredValue::new(item.file.id.clone());
        let last = (item.status, item.progress);
        let state = Memo::new(move |_| {
            let all = uploads.read();
            all.iter().find(|item| item.file.id == *id.read_value()).map_or(last, |item| (item.status, item.progress))
        });
        view! {
            <UploadRow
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
                        "relative rounded-lg border border-dashed p-6 text-center transition-colors",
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
                                <Icon icon=lucide::CLOUD_UPLOAD_ICON class="h-4 w-4" />
                                "Add files"
                            </Button>
                            <Button
                                on:click=move |_| upload.clear_files()
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                            >
                                <Icon icon=lucide::TRASH2_ICON class="h-4 w-4" />
                                "Remove all"
                            </Button>
                        </div>
                    </div>

                    <div class="rounded-lg border">
                        <Table>
                            <TableHeader>
                                <TableRow class="text-xs">
                                    <TableHead class="h-9 ps-4">"Name"</TableHead>
                                    <TableHead class="h-9">"Type"</TableHead>
                                    <TableHead class="h-9">"Size"</TableHead>
                                    <TableHead class="h-9 w-[100px] ps-4">"Actions"</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                <For each=move || uploads.get() key=|item| item.file.id.clone() children=row />
                            </TableBody>
                        </Table>
                    </div>
                </div>
            </Show>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />
        </div>
    }
}
