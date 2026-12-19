use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CAttachment6() -> impl IntoView {
    // Enforces the count and size limits, and reports them as errors. Nothing here uploads.
    let upload = use_file_upload(FileUploadOptions {
        multiple: true,
        max_files: Some(5),
        max_size: Some(10.0 * 1024.0 * 1024.0),
        accept: "image/*,.pdf,.csv".to_string(),
        ..Default::default()
    });
    let error = Memo::new(move |_| upload.errors().into_iter().next());
    let empty = Memo::new(move |_| upload.files().is_empty());
    let row = move |entry: FileWithPreview| {
        let name = entry.file.name();
        let remove = format!("Remove {name}");
        let media = match entry.preview.filter(|_| entry.file.is_image()) {
            // The filename sits beside the preview, so its alt stays empty.
            Some(src) => view! {
                <AttachmentMedia variant=AttachmentMediaVariant::Image>
                    <img src=src alt="" width=64 height=64 loading="lazy" decoding="async" />
                </AttachmentMedia>
            }
            .into_any(),
            None => view! {
                <AttachmentMedia>
                    <Icon icon=lucide::FILE_ICON />
                </AttachmentMedia>
            }
            .into_any(),
        };
        view! {
            <Attachment state=AttachmentState::Idle size=AttachmentSize::Sm class="w-full">
                {media}
                <AttachmentContent>
                    <AttachmentTitle>{name}</AttachmentTitle>
                    <AttachmentDescription>{format_bytes(entry.file.size())}</AttachmentDescription>
                </AttachmentContent>
                <AttachmentActions>
                    <AttachmentAction
                        on:click=move |_| upload.remove_file(&entry.id)
                        attr:aria-label=remove
                    >
                        <Icon icon=lucide::XICON />
                    </AttachmentAction>
                </AttachmentActions>
            </Attachment>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-2">
            // The picker is an attachment: its idle state draws the dashed border, and the card
            // shows the focus of the trigger that covers it.
            <Attachment state=AttachmentState::Idle class="w-full">
                <AttachmentMedia>
                    <Icon icon=lucide::UPLOAD_ICON />
                </AttachmentMedia>
                <AttachmentContent>
                    <AttachmentTitle>"Choose files"</AttachmentTitle>
                    <AttachmentDescription>"Images, PDF or CSV, up to 10 MB each"</AttachmentDescription>
                </AttachmentContent>
                <AttachmentTrigger
                    on:click=move |_| upload.open_file_dialog()
                    attr:aria-haspopup="dialog"
                    attr:aria-label="Choose files to attach"
                />
                <input
                    {..upload.input_props()}
                    class="sr-only"
                    tabindex="-1"
                    aria-label="Choose files to attach"
                />
            </Attachment>
            {move || {
                error.get().map(|error| view! { <p class="text-destructive text-xs" role="alert">{error}</p> })
            }}
            <Show
                when=move || !empty.get()
                fallback=|| view! {
                    <p class="text-muted-foreground text-xs" aria-live="polite">
                        "No files chosen yet."
                    </p>
                }
            >
                <div class="flex flex-col gap-1.5">
                    <For each=move || upload.files() key=|entry| entry.id.clone() children=row />
                </div>
            </Show>
        </div>
    }
}
