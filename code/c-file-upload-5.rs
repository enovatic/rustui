use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::time::Duration;

const MAX_FILES: usize = 5;
const MAX_SIZE: f64 = 10.0 * 1024.0 * 1024.0;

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

/// One step of a simulated upload, which sometimes fails past the halfway point.
fn advance(item: &mut UploadItem) {
    if item.status != Status::Uploading {
        return;
    }
    let progress = (item.progress + js_sys::Math::random() * 15.0 + 5.0).min(100.0);
    if progress > 50.0 && js_sys::Math::random() < 0.1 {
        item.status = Status::Failed;
        return;
    }
    item.progress = progress;
    if progress >= 100.0 {
        item.status = Status::Completed;
    }
}

#[component]
fn UploadRow(
    file: FileWithPreview,
    #[prop(into)] state: Signal<(Status, f64)>,
    #[prop(into)] on_remove: Callback<()>,
    #[prop(into)] on_retry: Callback<()>,
) -> impl IntoView {
    let name = file.file.name();
    let status = Memo::new(move |_| state.get().0);
    let picture = match file.preview.clone().filter(|_| file.file.is_image()) {
        Some(src) => {
            view! { <img src=src alt=name.clone() class="rounded-lg h-12 w-12 border object-cover" /> }.into_any()
        }
        None => view! {
            <div class="border-border text-muted-foreground rounded-lg flex h-12 w-12 items-center justify-center border">
                <Icon icon=file_icon(&file.file.mime()) class="size-4" />
            </div>
        }
        .into_any(),
    };
    view! {
        <div class="border-border bg-card rounded-lg border p-2.5">
            <div class="flex items-start gap-2.5">
                <div class="shrink-0">{picture}</div>

                <div class="min-w-0 flex-1">
                    <div class="mt-0.75 flex items-center justify-between">
                        <p class="inline-flex flex-col justify-center gap-1 truncate font-medium">
                            <span class="text-sm">{name}</span>
                            <span class="text-muted-foreground text-xs">{format_bytes(file.file.size())}</span>
                        </p>
                        <div class="flex items-center gap-2">
                            <Button
                                on:click=move |_| on_remove.run(())
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Icon
                                class="text-muted-foreground size-6 hover:bg-transparent hover:opacity-100"
                            >
                                <Icon icon=lucide::XICON class="size-4" />
                            </Button>
                        </div>
                    </div>

                    <Show when=move || status.get() == Status::Uploading>
                        <div class="mt-2">
                            <Progress value=Signal::derive(move || state.get().1) class="h-1" />
                        </div>
                    </Show>

                    <Show when=move || status.get() == Status::Failed>
                        <Alert variant=AlertVariant::Destructive class="mt-2 px-2 py-1">
                            <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-4" />
                            <AlertTitle class="text-xs">"Upload failed. Please try again."</AlertTitle>
                            <AlertAction>
                                <Button
                                    on:click=move |_| on_retry.run(())
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Icon
                                    class="text-muted-foreground size-6 hover:bg-transparent hover:opacity-100"
                                >
                                    <Icon icon=lucide::REFRESH_CW_ICON class="size-3.5" />
                                </Button>
                            </AlertAction>
                        </Alert>
                    </Show>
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
pub fn CFileUpload5() -> impl IntoView {
    let defaults = vec![
        stored("default-3", "image-1.png", 42048.0, "image/png", "https://picsum.photos/1000/800?grayscale&random=10"),
        stored("default-4", "image-2.png", 62807.0, "image/png", "https://picsum.photos/1000/800?grayscale&random=11"),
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
    let any = Memo::new(move |_| !uploads.read().is_empty());
    let tally =
        move |status: Status| Memo::new(move |_| uploads.read().iter().filter(|item| item.status == status).count());
    let (done, failed, pending) = (tally(Status::Completed), tally(Status::Failed), tally(Status::Uploading));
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
        <div class="w-full max-w-2xl">
            <div
                class=move || {
                    cn!(
                        "rounded-lg relative border border-dashed p-8 text-center transition-colors",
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
                            icon=lucide::UPLOAD_ICON
                            class=Signal::derive(move || {
                                cn!("h-6", if upload.is_dragging() { "text-primary" } else { "text-muted-foreground" })
                            })
                        />
                    </div>

                    <div class="space-y-2">
                        <h3 class="text-lg font-semibold">"Upload your files"</h3>
                        <p class="text-muted-foreground text-sm">"Drag and drop files here or click to browse"</p>
                        <p class="text-muted-foreground text-xs">
                            "Support for multiple file types up to " {format_bytes(MAX_SIZE)} " each"
                        </p>
                    </div>

                    <Button on:click=move |_| upload.open_file_dialog()>
                        <Icon icon=lucide::UPLOAD_ICON class="h-4 w-4" />
                        "Select files"
                    </Button>
                </div>
            </div>

            <Show when=move || any.get()>
                <div class="mt-6 flex items-center justify-between">
                    <div class="flex items-center gap-2">
                        <h4 class="text-sm font-medium">"Upload Progress"</h4>
                        <div class="flex items-center gap-2">
                            <Show when=move || { done.get() > 0 }>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::SuccessLight>
                                    "Completed: " {move || done.get()}
                                </Badge>
                            </Show>
                            <Show when=move || { failed.get() > 0 }>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::Destructive>
                                    "Failed: " {move || failed.get()}
                                </Badge>
                            </Show>
                            <Show when=move || { pending.get() > 0 }>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::Secondary>
                                    "Uploading: " {move || pending.get()}
                                </Badge>
                            </Show>
                        </div>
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

            <Show when=move || any.get()>
                <div class="mt-4 space-y-3">
                    <For each=move || uploads.get() key=|item| item.file.id.clone() children=row />
                </div>
            </Show>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />
        </div>
    }
}
