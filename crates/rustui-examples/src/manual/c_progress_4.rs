use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

fn status_message(progress: f64) -> &'static str {
    match progress {
        ..5.0 => "Initializing download...",
        5.0..15.0 => "Setting up environment...",
        15.0..25.0 => "Connecting to server...",
        25.0..35.0 => "Verifying permissions...",
        35.0..50.0 => "Downloading core files...",
        50.0..65.0 => "Downloading assets...",
        65.0..80.0 => "Downloading dependencies...",
        80.0..90.0 => "Extracting files...",
        90.0..95.0 => "Validating integrity...",
        95.0..100.0 => "Finalizing installation...",
        _ => "Download complete!",
    }
}

#[component]
pub fn CProgress4() -> impl IntoView {
    let progress = RwSignal::new(0.0);
    // Simule un téléchargement, qui recommence une fois terminé.
    let advance = move || {
        progress.update(|progress| {
            *progress = if *progress >= 100.0 { 0.0 } else { *progress + js_sys::Math::random() * 3.0 + 1.0 };
        });
    };
    Effect::new(move |_| {
        if let Ok(timer) = set_interval_with_handle(advance, Duration::from_millis(150)) {
            on_cleanup(move || timer.clear());
        }
    });
    view! {
        <div class="w-full max-w-xs space-y-2">
            <Progress value=progress>
                <ProgressLabel>"Workspace Setup"</ProgressLabel>
                <ProgressValue />
            </Progress>
            <div class="text-muted-foreground text-xs">{move || status_message(progress.get())}</div>
        </div>
    }
}
