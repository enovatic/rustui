use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::time::Duration;

/// Nom, points gagnés à chaque pas et taille finale.
const RENDITIONS: [(&str, u32, &str); 3] =
    [("2160p HEVC", 4, "1.4 GB"), ("1080p H.264", 7, "612 MB"), ("720p H.264", 11, "318 MB")];

/// Étapes qui suivent l'encodage : intitulé avant, pendant et après.
const AFTER_ENCODE: [(IconData, [&str; 3]); 2] = [
    (lucide::IMAGE_ICON, ["Generate thumbnails", "Generating 24 thumbnails", "Generated 24 thumbnails"]),
    (lucide::GLOBE_ICON, ["Publish to the CDN", "Publishing to the CDN", "Published to the CDN"]),
];

const STATUS: [Option<TraceLineStatus>; 3] = [Some(TraceLineStatus::Pending), Some(TraceLineStatus::Running), None];

#[component]
pub fn CTrace22() -> impl IntoView {
    let progress = RwSignal::new([0; RENDITIONS.len()]);
    // Étapes finies après l'encodage.
    let after = RwSignal::new(0);
    let encode_open = RwSignal::new(None::<bool>);
    let total = RENDITIONS.len();
    let finished = Memo::new(move |_| progress.get().iter().filter(|progress| **progress >= 100).count());
    let is_encoding = Memo::new(move |_| finished.get() < total);
    Effect::new(move |_| {
        let (is_encoding, done) = (is_encoding.get(), after.get());
        progress.track();
        if done == AFTER_ENCODE.len() {
            return;
        }
        let advance = move || match is_encoding {
            true => progress.update(|progress| {
                for (value, (_, speed, _)) in progress.iter_mut().zip(RENDITIONS) {
                    *value = (*value + speed).min(100);
                }
            }),
            false => after.set(done + 1),
        };
        let delay = Duration::from_millis(if is_encoding { 160 } else { 1200 });
        if let Ok(timer) = set_timeout_with_handle(advance, delay) {
            on_cleanup(move || timer.clear());
        }
    });
    let rendition = move |(index, (label, _, size)): (usize, (&'static str, u32, &'static str))| {
        let is_done = move || progress.get()[index] >= 100;
        view! {
            <TraceLine status=Signal::derive(move || (!is_done()).then_some(TraceLineStatus::Running))>
                <TraceTitle>{move || if is_done() { "Encoded" } else { "Encoding" }} {" "} {label}</TraceTitle>
                // Les pourcentages changent plusieurs fois par seconde : un lecteur d'écran n'entend que la fin.
                <TraceDescription attr:aria-hidden=move || (!is_done()).to_string()>
                    {move || match is_done() {
                        true => size.to_string(),
                        false => format!("{}%", progress.get()[index]),
                    }}
                </TraceDescription>
            </TraceLine>
        }
    };
    let step = move |(index, (icon, labels)): (usize, (IconData, [&'static str; 3]))| {
        // 0 : à venir, 1 : en cours, 2 : faite.
        let state = move || match after.get() {
            after if is_encoding.get() || after < index => 0,
            after if after == index => 1,
            _ => 2,
        };
        view! {
            <TraceLine status=Signal::derive(move || STATUS[state()])>
                <TraceIcon>
                    <Icon icon=icon />
                </TraceIcon>
                <TraceTitle>{move || labels[state()]}</TraceTitle>
            </TraceLine>
        }
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                    </TraceIcon>
                    <TraceTitle>"Uploaded launch-keynote.mov"</TraceTitle>
                    <TraceDescription>"1.8 GB"</TraceDescription>
                </TraceLine>
                <TraceCollapsible
                    open=Signal::derive(move || encode_open.get().unwrap_or_else(|| is_encoding.get()))
                    on_open_change=move |next| encode_open.set(Some(next))
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status=Signal::derive(move || {
                            is_encoding.get().then_some(TraceLineStatus::Running)
                        })>
                            <TraceIcon>
                                <Icon icon=lucide::VIDEO_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                {move || format!("{} {total} renditions", if is_encoding.get() { "Encoding" } else { "Encoded" })}
                            </TraceTitle>
                            <TraceDescription>{finished} " of " {total}</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{RENDITIONS.into_iter().enumerate().map(rendition).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                {AFTER_ENCODE.into_iter().enumerate().map(step).collect_view()}
            </Trace>
            <p role="status" class="sr-only">
                {move || (after.get() == AFTER_ENCODE.len()).then_some("Video ready, 4 renditions published")}
            </p>
        </div>
    }
}
