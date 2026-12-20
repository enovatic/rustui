use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy)]
struct Track {
    id: &'static str,
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    duration: &'static str,
    plays: &'static str,
    active: bool,
}

const TRACKS: [Track; 5] = [
    Track {
        id: "1",
        title: "Midnight City",
        artist: "M83",
        album: "Hurry Up, We're Dreaming",
        duration: "4:03",
        plays: "1.2B",
        active: true,
    },
    Track {
        id: "2",
        title: "Digital Love",
        artist: "Daft Punk",
        album: "Discovery",
        duration: "4:58",
        plays: "845M",
        active: false,
    },
    Track {
        id: "3",
        title: "Starlight",
        artist: "Muse",
        album: "Black Holes",
        duration: "3:59",
        plays: "720M",
        active: false,
    },
    Track {
        id: "4",
        title: "Take On Me",
        artist: "a-ha",
        album: "Hunting High and Low",
        duration: "3:48",
        plays: "1.8B",
        active: false,
    },
    Track {
        id: "5",
        title: "Blue Monday",
        artist: "New Order",
        album: "Power, Corruption",
        duration: "7:29",
        plays: "530M",
        active: false,
    },
];

#[component]
pub fn CSortable4() -> impl IntoView {
    let tracks = RwSignal::new(TRACKS.to_vec());
    let count = move || tracks.read().len();
    view! {
        <div class="mx-auto w-full max-w-md">
            <Frame spacing=FrameSpacing::Xs>
                <FrameHeader>
                    <div class="flex items-center justify-between">
                        <div>
                            <FrameTitle>"Queue"</FrameTitle>
                            <FrameDescription>{count} " tracks"</FrameDescription>
                        </div>
                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                            <Icon icon=lucide::LIST_MUSIC_ICON class="size-3" />
                            "Playlist"
                        </Badge>
                    </div>
                </FrameHeader>
                <Sortable
                    value=tracks
                    on_value_change=move |next| tracks.set(next)
                    get_item_value=|track: &Track| track.id.to_string()
                    class="space-y-0.5"
                >
                    <For each=move || tracks.get() key=|track| track.id let:track>
                        <SortableItem value=track.id>
                            <FramePanel class="p-0!">
                                <div class="group flex items-center gap-3 px-3 py-2.5">
                                    <SortableItemHandle class="text-muted-foreground hover:text-foreground">
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-4" />
                                    </SortableItemHandle>
                                    <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-md">
                                        <Icon icon=lucide::MUSIC_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <div class="min-w-0 flex-1">
                                        <p class=cn!(
                                            "truncate text-sm font-medium",
                                            if track.active { "text-primary" } else { "" }
                                        )>
                                            {track.title}
                                            {track
                                                .active
                                                .then(|| {
                                                    view! {
                                                        <Badge
                                                            variant=BadgeVariant::PrimaryLight
                                                            size=BadgeSize::Xs
                                                            class="ms-1.5 align-middle"
                                                        >
                                                            "Playing"
                                                        </Badge>
                                                    }
                                                })}
                                        </p>
                                        <p class="text-muted-foreground truncate text-xs">
                                            {track.artist} " · " {track.album}
                                        </p>
                                    </div>
                                    <div class="flex items-center gap-3">
                                        <span class="text-muted-foreground hidden text-xs tabular-nums sm:inline">
                                            {track.plays}
                                        </span>
                                        <span class="text-muted-foreground text-xs tabular-nums">{track.duration}</span>
                                    </div>
                                </div>
                            </FramePanel>
                        </SortableItem>
                    </For>
                </Sortable>
            </Frame>
        </div>
    }
}
