use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, PartialEq)]
struct Row {
    id: &'static str,
    name: &'static str,
    note: &'static str,
    detail: &'static str,
    state: AttachmentState,
}

const QUEUE: [Row; 5] = [
    Row {
        id: "terms",
        name: "annual-plan-terms.pdf",
        note: "Ready to upload",
        detail: "1.2 MB",
        state: AttachmentState::Idle,
    },
    Row {
        id: "replay",
        name: "session-replay.mp4",
        note: "Uploading",
        detail: "62%",
        state: AttachmentState::Uploading,
    },
    Row {
        id: "chargebacks",
        name: "chargeback-export.csv",
        note: "Scanning for card numbers",
        detail: "3.1 MB",
        state: AttachmentState::Processing,
    },
    Row {
        id: "ledger",
        name: "ledger-2024.xlsx",
        note: "Failed",
        detail: "connection dropped",
        state: AttachmentState::Error,
    },
    Row {
        id: "evidence",
        name: "dispute-evidence.pdf",
        note: "Uploaded",
        detail: "840 KB",
        state: AttachmentState::Done,
    },
];

fn media(state: AttachmentState) -> AnyView {
    let icon = match state {
        AttachmentState::Uploading => return view! { <Spinner /> }.into_any(),
        AttachmentState::Idle => lucide::CLOCK_ICON,
        AttachmentState::Processing => lucide::FILE_TEXT_ICON,
        AttachmentState::Error => lucide::TRIANGLE_ALERT_ICON,
        AttachmentState::Done => lucide::CHECK_ICON,
    };
    view! { <Icon icon=icon /> }.into_any()
}

#[component]
pub fn CAttachment5() -> impl IntoView {
    let rows = RwSignal::new(QUEUE.to_vec());
    let finished = move || rows.with(|rows| rows.iter().filter(|row| row.state == AttachmentState::Done).count());
    let retry = move |id| {
        rows.update(|rows| {
            for row in rows.iter_mut().filter(|row| row.id == id) {
                (row.state, row.note, row.detail) = (AttachmentState::Done, "Uploaded", "640 KB");
            }
        });
    };
    let row_view = move |row: Row| {
        let Row { id, name, note, detail, state } = row;
        let is_running = matches!(state, AttachmentState::Uploading | AttachmentState::Processing);
        let dismiss = if is_running { format!("Cancel upload of {name}") } else { format!("Remove {name}") };
        view! {
            <Attachment state=state class="w-full">
                <AttachmentMedia>{media(state)}</AttachmentMedia>
                <AttachmentContent>
                    <AttachmentTitle>{name}</AttachmentTitle>
                    <AttachmentDescription attr:title=format!("{note} ({detail})")>
                        {note}
                        <span
                            aria-hidden="true"
                            class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle"
                        />
                        {detail}
                    </AttachmentDescription>
                </AttachmentContent>
                <AttachmentActions>
                    {(state == AttachmentState::Error)
                        .then(|| {
                            view! {
                                <AttachmentAction
                                    r#type="button"
                                    attr:aria-label=format!("Retry {name}")
                                    on:click=move |_| retry(id)
                                >
                                    <Icon icon=lucide::ROTATE_CW_ICON />
                                </AttachmentAction>
                            }
                        })}
                    <AttachmentAction
                        r#type="button"
                        attr:aria-label=dismiss
                        on:click=move |_| rows.update(|rows| rows.retain(|row| row.id != id))
                    >
                        <Icon icon=lucide::XICON />
                    </AttachmentAction>
                </AttachmentActions>
            </Attachment>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-xl flex-col gap-2">
            <p class="text-muted-foreground text-xs" aria-live="polite">
                {finished}
                " of "
                {move || rows.with(Vec::len)}
                " uploaded"
            </p>
            <For each=move || rows.get() key=|row| (row.id, row.note) children=row_view />
            <Show when=move || rows.with(Vec::is_empty)>
                <p class="text-muted-foreground text-xs">"Nothing left in the queue."</p>
            </Show>
        </div>
    }
}
