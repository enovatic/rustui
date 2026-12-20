use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy)]
struct Channel {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    enabled: bool,
}

const CHANNELS: [Channel; 5] = [
    Channel { id: "1", name: "Email", description: "Send notifications via email", enabled: true },
    Channel { id: "2", name: "Push Notifications", description: "Browser and mobile push", enabled: true },
    Channel { id: "3", name: "SMS", description: "Text message alerts", enabled: false },
    Channel { id: "4", name: "Slack", description: "Post to Slack channels", enabled: true },
    Channel { id: "5", name: "Webhook", description: "Send to custom endpoint", enabled: false },
];

#[component]
pub fn CSortable5() -> impl IntoView {
    let channels = RwSignal::new(CHANNELS.to_vec());
    let is_enabled =
        move |id: &'static str| channels.with(|all| all.iter().any(|channel| channel.id == id && channel.enabled));
    let toggle = move |id: &'static str| {
        channels.update(|all| {
            if let Some(channel) = all.iter_mut().find(|channel| channel.id == id) {
                channel.enabled = !channel.enabled;
            }
        });
    };
    view! {
        <div class="mx-auto w-full max-w-md">
            <Frame spacing=FrameSpacing::Sm>
                <FrameHeader>
                    <FrameTitle>"Notification Priority"</FrameTitle>
                    <FrameDescription>"Drag to reorder by priority. Top channels are tried first."</FrameDescription>
                </FrameHeader>
                <Sortable
                    value=channels
                    on_value_change=move |next| channels.set(next)
                    get_item_value=|channel: &Channel| channel.id.to_string()
                    class="space-y-1"
                >
                    <For each=move || channels.get() key=|channel| channel.id let:channel>
                        <SortableItem value=channel.id>
                            <FramePanel class="p-0!">
                                <div class="flex items-center gap-3 px-3 py-2.5">
                                    <SortableItemHandle class="text-muted-foreground hover:text-foreground">
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-4" />
                                    </SortableItemHandle>
                                    <div class="min-w-0 flex-1">
                                        <p class="text-sm font-medium">{channel.name}</p>
                                        <p class="text-muted-foreground text-xs">{channel.description}</p>
                                    </div>
                                    <Switch
                                        checked=Signal::derive(move || is_enabled(channel.id))
                                        on_checked_change=move |_| toggle(channel.id)
                                    />
                                </div>
                            </FramePanel>
                        </SortableItem>
                    </For>
                </Sortable>
            </Frame>
        </div>
    }
}
