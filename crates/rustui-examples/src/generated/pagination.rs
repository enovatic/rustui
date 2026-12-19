// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/pagination (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination1() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination2() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink href="#" attr:aria-label="Go to previous page" size=ButtonSize::Icon>
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" attr:aria-label="Go to next page" size=ButtonSize::Icon>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination3() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="hover:border-border hover:border!">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="hover:border-border hover:border!">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination4() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" class="rounded-full" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="rounded-full">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true class=cn!("rounded-full")>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="rounded-full">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" class="rounded-full" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination5() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="justify-between gap-4">
                <PaginationItem class="flex items-center gap-1">
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                    <PaginationLink href="#">"2"</PaginationLink>
                    <PaginationLink href="#">"3"</PaginationLink>
                    <PaginationEllipsis />
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-2">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"Go to page"</span>
                    <Input r#type="number" attr:min="1" attr:max="10" attr:value="1" class="h-9 w-14 text-center" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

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

#[component]
pub fn CPagination7() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Default class="gap-2">
                        <Icon icon=lucide::ARROW_LEFT_ICON class="size-4" />
                        "Previous"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Default class="gap-2">
                        "Next"
                        <Icon icon=lucide::ARROW_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination8() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <span class="text-muted-foreground text-xs">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination9() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <span class="text-muted-foreground text-xs">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem class="flex gap-1">
                    <PaginationPrevious href="#" />
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination10() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"4"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationEllipsis />
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination11() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="rounded-md gap-0 overflow-hidden border">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page" class="border-border rounded-none border-0 border-e">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "1"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "2"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "3"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "4"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem class="border-border border-0 border-e">
                    <PaginationEllipsis />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page" class="rounded-none border-0">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination12() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem class="flex items-center gap-2">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"Rows per page"</span>
                    <NativeSelect class="w-18" default_value="25">
                        <NativeSelectOption value="10">"10"</NativeSelectOption>
                        <NativeSelectOption value="25">"25"</NativeSelectOption>
                        <NativeSelectOption value="50">"50"</NativeSelectOption>
                        <NativeSelectOption value="100">"100"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-3">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"1-25 of 100"</span>
                    <div class="flex gap-1">
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to first page">
                            <Icon icon=lucide::CHEVRON_FIRST_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                            <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to last page">
                            <Icon icon=lucide::CHEVRON_LAST_ICON class="size-4" />
                        </PaginationLink>
                    </div>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination13() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to first page">
                        <Icon icon=lucide::CHEVRON_FIRST_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <NativeSelect class="w-26" default_value="1">
                        <NativeSelectOption value="1">"Page 1"</NativeSelectOption>
                        <NativeSelectOption value="2">"Page 2"</NativeSelectOption>
                        <NativeSelectOption value="3">"Page 3"</NativeSelectOption>
                        <NativeSelectOption value="4">"Page 4"</NativeSelectOption>
                        <NativeSelectOption value="5">"Page 5"</NativeSelectOption>
                        <NativeSelectOption value="6">"Page 6"</NativeSelectOption>
                        <NativeSelectOption value="7">"Page 7"</NativeSelectOption>
                        <NativeSelectOption value="8">"Page 8"</NativeSelectOption>
                        <NativeSelectOption value="9">"Page 9"</NativeSelectOption>
                        <NativeSelectOption value="10">"Page 10"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to last page">
                        <Icon icon=lucide::CHEVRON_LAST_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination14() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem class="flex items-center gap-1">
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                    <PaginationLink href="#">"2"</PaginationLink>
                    <PaginationLink href="#">"3"</PaginationLink>
                    <PaginationLink href="#">"4"</PaginationLink>
                    <PaginationEllipsis />
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-2">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"Go to page"</span>
                    <Input r#type="number" attr:min="1" attr:max="10" attr:value="1" class="h-9 w-16 text-center" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}

#[component]
pub fn CPagination15() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <span class="text-muted-foreground text-sm">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-1">
                    <PaginationPrevious href="#" />
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                    <PaginationLink href="#">"2"</PaginationLink>
                    <PaginationLink href="#">"3"</PaginationLink>
                    <PaginationLink href="#">"4"</PaginationLink>
                    <PaginationEllipsis />
                    <PaginationNext href="#" />
                </PaginationItem>
                <PaginationItem>
                    <NativeSelect class="w-28">
                        <NativeSelectOption value="10">"10 / page"</NativeSelectOption>
                        <NativeSelectOption value="20">"20 / page"</NativeSelectOption>
                        <NativeSelectOption value="50">"50 / page"</NativeSelectOption>
                        <NativeSelectOption value="100">"100 / page"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
