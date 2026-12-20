use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard9() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <CardContent class="flex flex-col gap-5 p-0">
                <div class="relative h-48 w-full overflow-hidden">
                    <img src="https://picsum.photos/1000/800?grayscale&random=52" alt="16:9" width="1000" height="800" class="h-full w-full object-cover" />
                </div>
                <div class="flex flex-col items-center gap-4 p-6 pt-0">
                    <Badge variant=BadgeVariant::Outline>
                        <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                        "Trending"
                    </Badge>
                    <p class="text-foreground text-center text-sm">
                        "Making your design process faster and easier. Design tools for your team."
                    </p>
                    <Button class="w-fit">
                        "Get Started"
                        <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </div>
            </CardContent>
        </Card>
    }
}
