use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CFileUpload1() -> impl IntoView {
    let upload = use_file_upload(FileUploadOptions { accept: "image/*".to_string(), ..Default::default() });
    let image = Memo::new(move |_| upload.files().into_iter().next());
    let preview = Memo::new(move |_| image.get().and_then(|image| image.preview));
    let picture = move || match preview.get() {
        Some(src) => view! {
            <img class="size-full object-cover" src=src alt="Preview of uploaded image" width=32 height=32 />
        }
        .into_any(),
        None => view! { <Icon icon=lucide::CIRCLE_USER_ROUND_ICON class="opacity-60" size=16 /> }.into_any(),
    };
    let caption = move || match image.get() {
        Some(image) => {
            let name = image.file.name();
            view! {
                <div class="inline-flex gap-2 text-xs">
                    <p class="text-muted-foreground truncate" aria-live="polite">
                        {name.clone()}
                    </p>
                    " "
                    <button
                        on:click=move |_| upload.remove_file(&image.id)
                        class="text-destructive cursor-pointer font-medium hover:underline"
                        aria-label=format!("Remove {name}")
                    >
                        "Remove"
                    </button>
                </div>
            }
            .into_any()
        }
        None => view! {
            <div class="inline-flex gap-2 text-xs">
                <p class="text-muted-foreground truncate" aria-live="polite">
                    "No image attached"
                </p>
            </div>
        }
        .into_any(),
    };
    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="inline-flex items-center gap-2 align-top">
                <div
                    class="border-input rounded-md relative flex size-9 shrink-0 items-center justify-center overflow-hidden border"
                    aria-label=move || {
                        if preview.read().is_some() { "Preview of uploaded image" } else { "Default user avatar" }
                    }
                >
                    {picture}
                </div>
                <div class="relative inline-block">
                    <Button on:click=move |_| upload.open_file_dialog() attr:aria-haspopup="dialog">
                        {move || if image.read().is_some() { "Change image" } else { "Upload image" }}
                    </Button>
                    <input
                        {..upload.input_props()}
                        class="sr-only"
                        aria-label="Upload image file"
                        tabindex="-1"
                    />
                </div>
            </div>
            {caption}
        </div>
    }
}
