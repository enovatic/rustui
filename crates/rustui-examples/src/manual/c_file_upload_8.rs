use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{DragEvent, File, FileList, HtmlInputElement, Url};
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const MAX_FILES: usize = 5;
const MAX_SIZE: f64 = 10.0 * 1024.0 * 1024.0;

/// Image of the grid, already online or just added.
#[derive(Clone)]
struct SortableImage {
    id: String,
    src: String,
    alt: String,
}

#[derive(Clone)]
struct ImageFile {
    id: String,
    file: UploadSource,
    preview: String,
    progress: f64,
}

/// Size in bytes, with a space before the unit.
fn size_label(bytes: f64) -> String {
    let text = format_bytes_with(bytes, 1);
    match text.find(char::is_alphabetic) {
        Some(unit) if !text.contains(' ') => format!("{} {}", &text[..unit], &text[unit..]),
        _ => text,
    }
}

fn listed(files: Option<FileList>) -> Vec<File> {
    files.map(|files| (0..files.length()).filter_map(|at| files.item(at)).collect()).unwrap_or_default()
}

/// Opens the browser's file picker, then hands over what was chosen.
fn browse(picked: impl FnOnce(Vec<File>) + 'static) {
    let Ok(input) = document().create_element("input") else { return };
    let input: HtmlInputElement = input.unchecked_into();
    input.set_type("file");
    input.set_multiple(true);
    input.set_accept("image/*");
    let field = input.clone();
    let changed = Closure::once_into_js(move || picked(listed(field.files())));
    input.set_onchange(Some(changed.unchecked_ref()));
    input.click();
}

fn refusal(file: &File, count: usize) -> Option<String> {
    let problem = if !file.type_().starts_with("image/") {
        "File must be an image".to_string()
    } else if file.size() > MAX_SIZE {
        format!("File size must be less than {:.1}MB", MAX_SIZE / 1024.0 / 1024.0)
    } else if count >= MAX_FILES {
        format!("Maximum {MAX_FILES} files allowed")
    } else {
        return None;
    };
    Some(format!("{}: {problem}", file.name()))
}

fn simulate_upload(images: RwSignal<Vec<ImageFile>>, id: String) {
    let step = move || {
        let progress = images.try_update(|images| {
            let image = images.iter_mut().find(|image| image.id == id)?;
            image.progress = (image.progress + js_sys::Math::random() * 20.0).min(100.0);
            Some(image.progress)
        });
        if progress.flatten().is_some_and(|progress| progress < 100.0) {
            simulate_upload(images, id);
        }
    };
    set_timeout(step, Duration::from_millis(100));
}

fn keep(ev: &DragEvent) {
    ev.prevent_default();
    ev.stop_propagation();
}

#[component]
fn UploadProgress(
    image: ImageFile,
    images: RwSignal<Vec<ImageFile>>,
    card_class: &'static str,
    content_class: &'static str,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let ImageFile { id, file, progress, .. } = image;
    let progress =
        Memo::new(move |_| images.read().iter().find(|image| image.id == id).map_or(progress, |image| image.progress));
    view! {
        <Card class=card_class>
            <CardContent class=content_class>
                <div class="border-border flex size-[32px] shrink-0 items-center justify-center rounded-md border">
                    <Icon icon=lucide::IMAGE_ICON class="text-muted-foreground size-4" />
                </div>
                <div class="flex w-full flex-col gap-1.5">
                    <div class="-mt-2 flex w-full items-center justify-between gap-2.5">
                        <div class="flex items-center gap-2.5">
                            <span class="text-foreground text-xs leading-none font-medium">{file.name()}</span>
                            <span class="text-muted-foreground text-xs leading-none font-normal">
                                {size_label(file.size())}
                            </span>
                            <Show when=move || { progress.get() < 100.0 }>
                                <p class="text-muted-foreground text-xs">
                                    "Uploading... " {move || progress.get().round()} "%"
                                </p>
                            </Show>
                        </div>
                        <Button
                            on:click=move |_| on_remove.run(())
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            class="size-6"
                        >
                            <Icon icon=lucide::CIRCLE_XICON class="size-3.5" />
                        </Button>
                    </div>

                    <Progress
                        value=Signal::derive(move || progress.get())
                        class="h-1 transition-all duration-300 [&>div]:bg-zinc-950 dark:[&>div]:bg-zinc-50"
                    />
                </div>
            </CardContent>
        </Card>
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
pub fn CFileUpload8() -> impl IntoView {
    let images = RwSignal::new(Vec::<ImageFile>::new());
    let dragging = RwSignal::new(false);
    let errors = RwSignal::new(Vec::<String>::new());
    let all_images = RwSignal::new(Vec::from([1, 2, 3, 4, 5].map(|number| SortableImage {
        id: format!("default-{number}"),
        src: format!("https://picsum.photos/1000/800?grayscale&random={}", number + 5),
        alt: format!("Product view {number}"),
    })));

    let add_images = move |files: Vec<File>| {
        let count = images.read_untracked().len();
        let mut added = Vec::new();
        let mut refused = Vec::new();
        for file in files {
            if let Some(error) = refusal(&file, count) {
                refused.push(error);
                continue;
            }
            added.push(ImageFile {
                id: format!("{}-{}", js_sys::Date::now(), js_sys::Math::random()),
                preview: Url::create_object_url_with_blob(&file).unwrap_or_default(),
                file: file.into(),
                progress: 0.0,
            });
        }
        if !refused.is_empty() {
            errors.update(|errors| errors.extend(refused));
        }
        for image in &added {
            simulate_upload(images, image.id.clone());
        }
        all_images.update(|all| {
            all.extend(added.iter().map(|image| SortableImage {
                id: image.id.clone(),
                src: image.preview.clone(),
                alt: image.file.name(),
            }));
        });
        images.update(|images| images.extend(added));
    };
    let remove_image = move |id: &str| {
        all_images.update(|all| all.retain(|image| image.id != id));
        images.update(|images| {
            if let Some(at) = images.iter().position(|image| image.id == id) {
                let _ = Url::revoke_object_url(&images.remove(at).preview);
            }
        });
    };
    let count = Memo::new(move |_| images.read().len());
    let reorder = move |next: Vec<SortableImage>| {
        all_images.set(next);
        toast::success("Images reordered successfully!").duration(Duration::from_secs(3)).show();
    };
    view! {
        <div class="w-full max-w-4xl">
            <div class="mb-4 text-center">
                <p class="text-muted-foreground text-sm">
                    "Upload up to " {MAX_FILES} " images (JPG, PNG, GIF, WebP, max" " " {size_label(MAX_SIZE)}
                    " each). " <br /> "Drag and drop images to reorder."
                    {move || Some(count.get()).filter(|count| *count > 0).map(|count| format!(" {count}/{MAX_FILES} uploaded."))}
                </p>
            </div>

            <div class="mb-6">
                <Sortable
                    value=all_images
                    on_value_change=reorder
                    get_item_value=|image: &SortableImage| image.id.clone()
                    strategy=SortableStrategy::Grid
                    class="grid auto-rows-fr grid-cols-5 gap-2.5"
                >
                    <For each=move || all_images.get() key=|image| image.id.clone() let:image>
                        <SortableItem value=image.id.clone()>
                            <div class="bg-accent/50 group/item border-border hover:bg-accent/70 relative flex shrink-0 items-center justify-center rounded-md border shadow-none transition-all duration-200 hover:z-10 data-[dragging=true]:z-50">
                                <img
                                    src=image.src.clone()
                                    class="pointer-events-none h-[120px] w-full rounded-md object-cover"
                                    alt=image.alt.clone()
                                />
                                <SortableItemHandle class="absolute start-2 top-2 cursor-grab opacity-0 group-hover/item:opacity-100 active:cursor-grabbing">
                                    <Button
                                        variant=ButtonVariant::Outline
                                        size=ButtonSize::Icon
                                        class="size-6 rounded-full dark:bg-zinc-800 hover:dark:bg-zinc-700"
                                    >
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-3.5" />
                                    </Button>
                                </SortableItemHandle>
                                <Button
                                    on:click={
                                        let id = image.id.clone();
                                        move |_| remove_image(&id)
                                    }
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Icon
                                    class="absolute end-2 top-2 size-6 rounded-full opacity-0 shadow-sm group-hover/item:opacity-100 dark:bg-zinc-800 hover:dark:bg-zinc-700"
                                >
                                    <Icon icon=lucide::XICON class="size-3.5" />
                                </Button>
                            </div>
                        </SortableItem>
                    </For>
                </Sortable>
            </div>

            <Card
                class=Signal::derive(move || {
                    cn!(
                        "rounded-md border-dashed shadow-none transition-colors",
                        if dragging.get() {
                            "border-primary bg-primary/5"
                        } else {
                            "border-muted-foreground/25 hover:border-muted-foreground/50"
                        }
                    )
                })
                on:dragenter=move |ev: DragEvent| {
                    keep(&ev);
                    dragging.set(true);
                }
                on:dragleave=move |ev: DragEvent| {
                    keep(&ev);
                    dragging.set(false);
                }
                on:dragover=move |ev: DragEvent| keep(&ev)
                on:drop=move |ev: DragEvent| {
                    keep(&ev);
                    dragging.set(false);
                    add_images(listed(ev.data_transfer().and_then(|data| data.files())));
                }
            >
                <CardContent class="text-center">
                    <div class="border-border mx-auto mb-3 flex size-[32px] items-center justify-center rounded-full border">
                        <Icon icon=lucide::CLOUD_UPLOAD_ICON class="size-4" />
                    </div>
                    <h3 class="text-foreground mb-0.5 text-sm font-medium">"Choose a file or drag & drop here."</h3>
                    <span class="text-secondary-foreground mb-3 block text-xs font-normal">
                        "JPEG, PNG, up to " {size_label(MAX_SIZE)} "."
                    </span>
                    <Button size=ButtonSize::Sm on:click=move |_| browse(add_images)>
                        "Browse File"
                    </Button>
                </CardContent>
            </Card>

            <Show when=move || { count.get() > 0 }>
                <div class="mt-6 space-y-3">
                    <For each=move || images.get() key=|image| image.id.clone() let:image>
                        <UploadProgress
                            image=image.clone()
                            images=images
                            card_class="rounded-md shadow-none"
                            content_class="flex items-center gap-2 p-2.5"
                            on_remove=move |()| remove_image(&image.id)
                        />
                    </For>
                </div>
            </Show>

            <UploadErrors errors=errors />
        </div>
    }
}
