use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard7() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent class="flex flex-col gap-4">
                <div class="relative h-48 w-full overflow-hidden rounded-lg">
                    <img src="https://picsum.photos/1000/800?grayscale&random=18" alt="16:9" width="1000" height="800" class="h-full w-full object-cover" />
                </div>
                <div class="flex items-center justify-between gap-5">
                    <Badge variant=BadgeVariant::Outline>
                        <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                        "Trending"
                    </Badge>
                    <div class="flex items-center gap-1">
                        <Icon icon=lucide::SPARKLES_ICON decorative=false attr:aria-hidden="true" />
                        <span class="text-secondary-foreground text-xs font-medium">"Featured"</span>
                    </div>
                </div>
                <p class="text-foreground text-sm">
                    "Simplifying your workflow from day one. Manage your tasks, projects, and team in one place."
                </p>
                <Button>
                    "Get Started"
                    <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </CardContent>
        </Card>
    }
}
