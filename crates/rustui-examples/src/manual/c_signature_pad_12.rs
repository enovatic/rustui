use js_sys::Array;
use leptos::prelude::*;
use leptos::task::spawn_local;
use rustui::*;
// Needs `web-sys` with its `File` and `FilePropertyBag` features.
use web_sys::{File, FilePropertyBag};

#[component]
pub fn CSignaturePad12() -> impl IntoView {
    // `api` reaches the pad from code outside its tree, such as a form's
    // submit handler.
    let pad = SignaturePadApi::new();
    let upload = RwSignal::new(None::<(String, f64)>);
    let empty = RwSignal::new(true);

    let prepare_upload = move |_| {
        spawn_local(async move {
            let options = SignaturePadExportOptions { scale: 3.0, ..Default::default() };
            let Some(blob) = pad.to_blob(&options).await else { return };
            let png = FilePropertyBag::new();
            png.set_type("image/png");
            let file = File::new_with_blob_sequence_and_options(&Array::of1(&blob), "signature.png", &png);
            let Ok(file) = file else { return };
            // Append `file` to a FormData and POST it to your own endpoint.
            upload.set(Some((file.name(), file.size())));
        });
    };
    let clear = move |_| {
        pad.clear();
        // This button disables itself, so focus moves to the pad.
        pad.focus();
    };
    let on_change = move |strokes: Vec<SignaturePadStroke>| {
        empty.set(strokes.is_empty());
        upload.set(None);
    };

    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-3">
            <SignaturePad api=pad on_value_change=on_change>
                <SignaturePadArea class="h-44">
                    <SignaturePadGuide />
                    <SignaturePadPlaceholder />
                </SignaturePadArea>
            </SignaturePad>
            <div class="flex items-center gap-2">
                <Button disabled=empty on:click=prepare_upload>
                    "Attach as PNG"
                </Button>
                <Button variant=ButtonVariant::Ghost disabled=empty on:click=clear>
                    "Clear"
                </Button>
                <p role="status" class="text-muted-foreground ms-auto truncate text-sm">
                    {move || upload.get().map(|(name, size)| format!("{name}, {:.1} KB", size / 1024.0))}
                </p>
            </div>
        </div>
    }
}
