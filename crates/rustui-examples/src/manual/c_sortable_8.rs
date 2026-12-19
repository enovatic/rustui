use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy)]
struct Task {
    id: &'static str,
    title: &'static str,
}

const TASKS: [Task; 5] = [
    Task { id: "1", title: "Draft the release notes" },
    Task { id: "2", title: "Review open pull requests" },
    Task { id: "3", title: "Update the changelog" },
    Task { id: "4", title: "Cut the release tag" },
    Task { id: "5", title: "Announce on the blog" },
];

/// Simulated backend. Replace it with a call to your server.
/// It refuses about one save in four, so that the rollback is easy to see.
async fn persist_order() -> Result<(), &'static str> {
    let (answer, answered) = oneshot::channel();
    let reply = move || {
        let _ = answer.send(if js_sys::Math::random() < 0.25 { Err("Network error") } else { Ok(()) });
    };
    set_timeout(reply, Duration::from_millis(700));
    answered.await.unwrap_or(Err("Network error"))
}

#[component]
pub fn CSortable8() -> impl IntoView {
    let items = RwSignal::new(TASKS.to_vec());
    let place = move |id: &'static str| {
        Memo::new(move |_| items.with(|items| items.iter().position(|item| item.id == id)).map_or(0, |at| at + 1))
    };
    // `on_value_change` has already shown the new order. `previous_value` is the order before the drag.
    let save = move |commit: SortableCommit<Task>| {
        let SortableCommit { value, previous_value, over_index, .. } = commit;
        let title = value[over_index].title;
        toast::promise(persist_order(), toast::loading("Saving order..."), move |answer| match answer {
            Ok(()) => toast::success(format!("Saved \"{title}\" at position {}", over_index + 1)),
            Err(_) => {
                items.set(previous_value);
                toast::error("Could not save the new order. Restored.")
            }
        });
    };
    view! {
        <div class="mx-auto w-full max-w-xl p-6">
            <Sortable
                value=items
                on_value_change=move |next| items.set(next)
                on_value_commit=save
                get_item_value=|item: &Task| item.id.to_string()
                class="space-y-2"
            >
                <For each=move || items.get() key=|item| item.id let:item>
                    <SortableItem value=item.id>
                        <div class="bg-background border-border flex items-center gap-3 rounded-md border p-3">
                            <SortableItemHandle class="text-muted-foreground hover:text-foreground">
                                <Icon icon=lucide::GRIP_VERTICAL_ICON class="h-4 w-4" />
                            </SortableItemHandle>
                            <Badge variant=BadgeVariant::Outline class="tabular-nums">
                                {place(item.id)}
                            </Badge>
                            <span class="min-w-0 flex-1 truncate text-sm font-medium">{item.title}</span>
                        </div>
                    </SortableItem>
                </For>
            </Sortable>
        </div>
    }
}
