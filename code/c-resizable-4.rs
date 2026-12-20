use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[300px] border">
                <ResizablePanel default_size="50%">
                    <div class="flex h-[200px] items-center justify-center p-6">
                        <span class="font-semibold">"One"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle with_handle=true />
                <ResizablePanel default_size="50%">
                    <ResizablePanelGroup orientation=Orientation::Vertical>
                        <ResizablePanel default_size="25%">
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="font-semibold">"Two"</span>
                            </div>
                        </ResizablePanel>
                        <ResizableHandle with_handle=true />
                        <ResizablePanel default_size="75%">
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="font-semibold">"Three"</span>
                            </div>
                        </ResizablePanel>
                    </ResizablePanelGroup>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
