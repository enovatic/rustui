use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination6() -> impl IntoView {
    view! {
        <Card class="p-2">
            <CardContent class="p-0">
                <Pagination>
                    <PaginationContent>
                        <PaginationItem>
                            <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page" class="hover:bg-muted h-8 w-8 rounded-full">
                                <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                            </PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#" is_active=true class="bg-primary text-primary-foreground hover:bg-primary/90">
                                "1"
                            </PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#" is_active=false class="hover:bg-muted">
                                "2"
                            </PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#" is_active=false class="hover:bg-muted">
                                "3"
                            </PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationEllipsis />
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#">"10"</PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#">"11"</PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#">"12"</PaginationLink>
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page" class="hover:bg-muted h-8 w-8 rounded-full">
                                <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                            </PaginationLink>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </CardContent>
        </Card>
    }
}
