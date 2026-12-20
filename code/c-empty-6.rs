use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="w-full max-w-md border border-dashed py-12">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Upload files"</EmptyTitle>
                    <EmptyDescription>"Drag and drop files here, or click to browse."</EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                        <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                        "Browse Files"
                    </Button>
                    <EmptyDescription class="text-xs">"PNG, JPG, SVG up to 10MB"</EmptyDescription>
                </EmptyContent>
            </Empty>
        </div>
    }
}
