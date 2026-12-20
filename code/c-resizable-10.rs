use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable10() -> impl IntoView {
    let sizes = RwSignal::new(PanelLayout::from([("left".to_string(), 30.0), ("right".to_string(), 70.0)]));
    let shown = move |panel: &str| sizes.with(|sizes| sizes.get(panel).map(|size| size.round()));
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup
                orientation=Orientation::Horizontal
                class="rounded-2xl min-h-[200px] border"
                on_layout_change=move |layout| sizes.set(layout)
            >
                <ResizablePanel id="left" default_size=30.0 min_size=20.0>
                    <div class="flex h-full flex-col items-center justify-center gap-2 p-6">
                        <span class="text-sm font-semibold">{move || shown("left")} "%"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle with_handle=true />
                <ResizablePanel id="right" default_size=70.0 min_size=30.0>
                    <div class="flex h-full flex-col items-center justify-center gap-2 p-6">
                        <span class="text-sm font-semibold">{move || shown("right")} "%"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
