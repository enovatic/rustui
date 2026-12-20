use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const MAX_SIZE: f64 = 2.0 * 1024.0 * 1024.0;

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
pub fn CFileUpload2() -> impl IntoView {
    let upload = use_file_upload(FileUploadOptions {
        max_size: Some(MAX_SIZE),
        accept: "image/*".to_string(),
        ..Default::default()
    });
    let avatar = Memo::new(move |_| upload.files().into_iter().next());
    let preview = Memo::new(move |_| avatar.get().and_then(|avatar| avatar.preview));
    let picture = move || match preview.get() {
        Some(src) => view! { <img src=src alt="Avatar" class="h-full w-full object-cover" /> }.into_any(),
        None => view! {
            <div class="flex h-full w-full items-center justify-center">
                <Icon icon=lucide::USER_ICON class="text-muted-foreground size-6" />
            </div>
        }
        .into_any(),
    };
    let remove = move |_| {
        if let Some(avatar) = avatar.get_untracked() {
            upload.remove_file(&avatar.id);
        }
    };
    view! {
        <div class="flex flex-col items-center gap-4">
            <div class="relative">
                <div
                    class=move || {
                        cn!(
                            "group/avatar relative h-24 w-24 cursor-pointer overflow-hidden rounded-full border border-dashed transition-colors",
                            if upload.is_dragging() {
                                "border-primary bg-primary/5"
                            } else {
                                "border-muted-foreground/25 hover:border-muted-foreground/20"
                            },
                            if preview.read().is_some() { "border-solid" } else { "" }
                        )
                    }
                    {..upload.drop_props()}
                    on:click=move |_| upload.open_file_dialog()
                >
                    <input {..upload.input_props()} class="sr-only" />
                    {picture}
                </div>
                <Show when=move || avatar.read().is_some()>
                    <Button
                        size=ButtonSize::Icon
                        variant=ButtonVariant::Outline
                        on:click=remove
                        class="absolute end-0.5 top-0.5 z-10 size-6 rounded-full dark:bg-zinc-800 hover:dark:bg-zinc-700"
                        attr:aria-label="Remove avatar"
                    >
                        <Icon icon=lucide::XICON class="size-3.5" />
                    </Button>
                </Show>
            </div>

            <div class="space-y-0.5 text-center">
                <p class="text-sm font-medium">
                    {move || if avatar.read().is_some() { "Avatar uploaded" } else { "Upload avatar" }}
                </p>
                <p class="text-muted-foreground text-xs">"PNG, JPG up to " {format_bytes(MAX_SIZE)}</p>
            </div>

            <UploadErrors errors=Signal::derive(move || upload.errors()) />
        </div>
    }
}
