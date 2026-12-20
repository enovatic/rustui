use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Uploading,
    Done,
    Failed,
}

#[derive(Clone, Copy)]
struct QueuedFile {
    name: &'static str,
    /// Type MIME, connu même quand le nom ne dit rien d'utile.
    mime: &'static str,
    size: u32,
    progress: i32,
    status: Status,
}

const QUEUE: [QueuedFile; 4] = [
    QueuedFile {
        name: "vendor-contract-2027.pdf",
        mime: "application/pdf",
        size: 2_140_000,
        progress: 100,
        status: Status::Done,
    },
    QueuedFile {
        name: "q4-forecast.xlsx",
        mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        size: 1_460_000,
        progress: 72,
        status: Status::Uploading,
    },
    QueuedFile {
        name: "onboarding-walkthrough.mov",
        mime: "video/quicktime",
        size: 48_600_000,
        progress: 18,
        status: Status::Uploading,
    },
    QueuedFile {
        name: "brand-assets.zip",
        mime: "application/zip",
        size: 12_400_000,
        progress: 38,
        status: Status::Failed,
    },
];

/// Unités décimales, comme dans le Finder : la taille lue ici est celle vue en choisissant le fichier.
fn format_size(bytes: u32) -> String {
    match bytes {
        0..1_000_000 => format!("{} KB", (f64::from(bytes) / 1_000.0).round()),
        _ => format!("{:.1} MB", f64::from(bytes) / 1_000_000.0),
    }
}

fn state_view(file: QueuedFile) -> AnyView {
    let QueuedFile { name, progress, status, .. } = file;
    if status == Status::Uploading {
        return view! {
            <div class="flex h-4 items-center gap-2">
                <Progress value=f64::from(progress) attr:aria-label=format!("Uploading {name}") class="flex-1" />
                <span class="text-muted-foreground w-8 text-right text-xs tabular-nums">{progress} "%"</span>
            </div>
        }
        .into_any();
    }
    let result = match status {
        Status::Failed => view! { <span class="text-destructive">"Failed at " {progress} "%"</span> }.into_any(),
        _ => "Uploaded".into_any(),
    };
    view! {
        <p class="text-muted-foreground text-xs leading-4">
            {format_size(file.size)}
            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
            {result}
        </p>
    }
    .into_any()
}

#[component]
pub fn CFileType8() -> impl IntoView {
    let files = RwSignal::new(QUEUE.to_vec());
    let summary_ref = NodeRef::<leptos::html::P>::new();
    let count = |files: &[QueuedFile], status| files.iter().filter(|file| file.status == status).count();
    let summary = move || {
        files.with(|files| {
            let failed = match count(files, Status::Failed) {
                0 => String::new(),
                failed => format!(", {failed} failed"),
            };
            match files.len() {
                0 => "No files in the queue.".to_string(),
                total => format!("{} of {total} uploaded{failed}", count(files, Status::Done)),
            }
        })
    };
    // Le bouton cliqué disparaît avec sa ligne : le focus passe d'abord au résumé, qui annonce le nouveau compte.
    let change = move |edit: &dyn Fn(&mut Vec<QueuedFile>)| {
        if let Some(summary) = summary_ref.get_untracked() {
            let _ = summary.focus();
        }
        files.update(|files| edit(files));
    };
    let retry = move |name| {
        change(&|files| {
            for file in files.iter_mut().filter(|file| file.name == name) {
                (file.progress, file.status) = (100, Status::Done);
            }
        });
    };
    let remove = move |name| change(&|files| files.retain(|file| file.name != name));
    let row = move |file: QueuedFile| {
        let name = file.name;
        let is_running = file.status == Status::Uploading;
        let removal = if is_running { format!("Cancel upload of {name}") } else { format!("Remove {name}") };
        let retry_button = move || {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=format!("Retry upload of {name}")
                    on:click=move |_| retry(name)
                >
                    <Icon icon=lucide::ROTATE_CW_ICON />
                </Button>
            }
        };
        view! {
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type(file.mime) size=FileTypeSize::Sm attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title=name>
                            {name}
                        </span>
                    </ItemTitle>
                    {state_view(file)}
                </ItemContent>
                <ItemActions>
                    {(file.status == Status::Failed).then(retry_button)}
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=removal
                        on:click=move |_| remove(name)
                    >
                        <Icon icon=lucide::XICON />
                    </Button>
                </ItemActions>
            </Item>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-3">
            <p node_ref=summary_ref role="status" tabindex="-1" class="text-muted-foreground text-xs outline-none">
                {summary}
            </p>
            <Show when=move || !files.with(Vec::is_empty)>
                <ItemGroup attr:aria-label="Upload queue">
                    <For each=move || files.get() key=|file| (file.name, file.progress) children=row />
                </ItemGroup>
            </Show>
        </div>
    }
}
