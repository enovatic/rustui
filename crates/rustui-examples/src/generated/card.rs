// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/card (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard1() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader>
                <CardTitle>"Default Card"</CardTitle>
                <CardDescription>"This card uses the default size variant."</CardDescription>
            </CardHeader>
            <CardContent>
                <p>
                    r#"The card component supports a size prop that defaults to "default" for standard spacing and sizing."#
                </p>
            </CardContent>
            <CardFooter>
                <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
            </CardFooter>
        </Card>
    }
}

#[component]
pub fn CCard2() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="border-b">
                <CardTitle>"Header with Border"</CardTitle>
                <CardDescription>"This is a card with a header that has a bottom border."</CardDescription>
            </CardHeader>
            <CardContent>
                <p>
                    "The header has a border-b class applied, creating a visual separation between the header and content sections."
                </p>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard3() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-0 p-0">
            <CardHeader class="flex items-center justify-between px-4 py-2">
                <CardTitle>"Header"</CardTitle>
                <CardAction>
                    <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
                </CardAction>
            </CardHeader>
            <CardContent class="border-y px-4 py-3">
                <p>
                    "The footer has a border-t class applied, creating a visual separation between the content and footer sections."
                </p>
            </CardContent>
            <CardFooter class="border-none px-4 py-3">
                <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
            </CardFooter>
        </Card>
    }
}

#[component]
pub fn CCard4() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="border-b">
                <CardTitle>"Header with Border"</CardTitle>
            </CardHeader>
            <CardContent>
                <p>
                    "The footer has a border-t class applied, creating a visual separation between the content and footer sections."
                </p>
            </CardContent>
            <CardFooter class="border-t">
                <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
            </CardFooter>
        </Card>
    }
}

#[component]
pub fn CCard5() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-2 pt-5">
            <CardHeader>
                <CardTitle>"Need a help in Claim?"</CardTitle>
            </CardHeader>
            <CardContent class="mb-2">
                <p>"Go to this step by step guideline process on how to certify for your weekly benefits:"</p>
            </CardContent>
            <CardFooter class="py-2">
                <Button variant=ButtonVariant::Link class="px-0">
                    "See our guideline"
                    <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </CardFooter>
        </Card>
    }
}

#[component]
pub fn CCard6() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-2 pt-5">
            <CardHeader class="flex items-center justify-between">
                <CardTitle>"Need a help in Claim?"</CardTitle>
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon)>
                        <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-48">
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Team Settings"</DropdownMenuLabel>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                                <span>"Manage members"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                                <span>"Team preferences"</span>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Open dashboard"</span>
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </CardHeader>
            <CardContent class="mb-2">
                <p>"Go to this step by step guideline process on how to certify for your weekly benefits:"</p>
            </CardContent>
            <CardFooter>
                <Button size=ButtonSize::Sm>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <span class="text-xs">"@shadcn"</span>
                </Button>
            </CardFooter>
        </Card>
    }
}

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

#[component]
pub fn CCard8() -> impl IntoView {
    view! {
        <Card class="group/card relative h-96 w-full max-w-xs overflow-hidden border-0 p-0!">
            <img src="https://picsum.photos/1000/800?grayscale&random=62" alt="Background" width="1000" height="800" class="absolute inset-0 size-full object-cover transition-transform duration-500 group-hover/card:scale-110" />
            <div class="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/60 to-transparent transition-opacity duration-500 group-hover/card:from-black/70" />
            <div class="relative flex h-full flex-col justify-end p-6">
                <h3 class="text-xl font-bold text-white">"Image Scale Effect"</h3>
                <p class="mt-2 text-sm text-white/90">
                    "This card features a smooth image scaling effect and background overlay on hover."
                </p>
            </div>
        </Card>
    }
}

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

#[component]
pub fn CCard10() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <CardContent class="flex items-center gap-5 p-0">
                <div class="group/card relative flex h-96 w-full flex-col justify-end overflow-hidden">
                    <img src="https://picsum.photos/1000/800?grayscale&random=76" alt="16:9" width="1000" height="800" class="absolute inset-0 size-full object-cover transition-transform duration-500 group-hover/card:scale-110" />
                    <div class="absolute inset-x-0 top-0 h-1/2 bg-linear-to-b from-black/60 to-transparent" />
                    <div class="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/60 to-transparent" />
                    <div class="absolute top-0 right-0 left-0 flex flex-wrap items-center gap-3 p-6">
                        <div class="relative">
                            <Avatar class="size-10">
                                <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                <AvatarFallback>"JB"</AvatarFallback>
                            </Avatar>
                            <span class="absolute -top-0.5 -right-0.5">
                                <svg viewBox="0 0 15 16" class="size-4" inner_html={r##"<path class="fill-blue-500" d="M14.5425 6.8973L13.5 5.8398C13.4273 5.76858 13.3699 5.68331 13.3312 5.58919C13.2925 5.49507 13.2734 5.39405 13.275 5.2923V3.7923C13.274 3.58681 13.2324 3.38353 13.1527 3.19414C13.0729 3.00476 12.9565 2.833 12.8101 2.68874C12.6638 2.54448 12.4904 2.43055 12.2998 2.35351C12.1093 2.27647 11.9055 2.23783 11.7 2.2398H10.2C10.0982 2.24141 9.99722 2.22228 9.9031 2.1836C9.80898 2.14492 9.72371 2.08749 9.65249 2.0148L8.60249 0.957304C8.30998 0.665106 7.91344 0.500977 7.49999 0.500977C7.08654 0.500977 6.68999 0.665106 6.39749 0.957304L5.33999 1.9998C5.26876 2.07249 5.1835 2.12992 5.08937 2.1686C4.99525 2.20728 4.89424 2.22641 4.79249 2.2248H3.29249C3.08699 2.22578 2.88371 2.26735 2.69432 2.34713C2.50494 2.4269 2.33318 2.54331 2.18892 2.68966C2.04466 2.83602 1.93073 3.00943 1.85369 3.19994C1.77665 3.39046 1.73801 3.59431 1.73999 3.7998V5.2998C1.74159 5.40155 1.72247 5.50256 1.68378 5.59669C1.6451 5.69081 1.58767 5.77608 1.51499 5.8473L0.457487 6.8973C0.165289 7.18981 0.00115967 7.58635 0.00115967 7.9998C0.00115967 8.41325 0.165289 8.80979 0.457487 9.1023L1.49999 10.1598C1.57267 10.231 1.6301 10.3163 1.66878 10.4104C1.70747 10.5045 1.72659 10.6056 1.72499 10.7073V12.2073C1.72597 12.4128 1.76754 12.6161 1.84731 12.8055C1.92709 12.9949 2.04349 13.1666 2.18985 13.3109C2.3362 13.4551 2.50961 13.5691 2.70013 13.6461C2.89064 13.7231 3.0945 13.7618 3.29999 13.7598H4.79999C4.90174 13.7582 5.00275 13.7773 5.09687 13.816C5.191 13.8547 5.27627 13.9121 5.34749 13.9848L6.40499 15.0423C6.69749 15.3345 7.09404 15.4986 7.50749 15.4986C7.92094 15.4986 8.31748 15.3345 8.60999 15.0423L9.65999 13.9998C9.73121 13.9271 9.81647 13.8697 9.9106 13.831C10.0047 13.7923 10.1057 13.7732 10.2075 13.7748H11.7075C12.1212 13.7748 12.518 13.6104 12.8106 13.3179C13.1031 13.0253 13.2675 12.6285 13.2675 12.2148V10.7148C13.2659 10.6131 13.285 10.512 13.3237 10.4179C13.3624 10.3238 13.4198 10.2385 13.4925 10.1673L14.55 9.1098C14.6953 8.96434 14.8104 8.79157 14.8887 8.60146C14.9671 8.41134 15.007 8.20761 15.0063 8.00199C15.0056 7.79638 14.9643 7.59293 14.8847 7.40334C14.8051 7.21376 14.6888 7.04178 14.5425 6.8973Z" /><path class="fill-white" d="M10.635 6.6498L6.95249 10.2498C6.90055 10.3024 6.83864 10.3441 6.77038 10.3724C6.70212 10.4007 6.62889 10.4152 6.55499 10.4148C6.48062 10.4138 6.40719 10.398 6.33896 10.3684C6.27073 10.3388 6.20905 10.2959 6.15749 10.2423L4.37999 8.4423C4.32532 8.39026 4.28169 8.32775 4.25169 8.25849C4.22169 8.18923 4.20593 8.11464 4.20536 8.03916C4.20479 7.96369 4.21941 7.88887 4.24836 7.81916C4.27731 7.74946 4.31999 7.68629 4.37387 7.63342C4.42774 7.58056 4.4917 7.53908 4.56194 7.51145C4.63218 7.48382 4.70726 7.47061 4.78271 7.4726C4.85816 7.4746 4.93244 7.49176 5.00112 7.52306C5.0698 7.55436 5.13148 7.59917 5.18249 7.6548L6.56249 9.0573L9.84749 5.8473C9.95296 5.74197 10.0959 5.6828 10.245 5.6828C10.394 5.6828 10.537 5.74197 10.6425 5.8473C10.6953 5.90016 10.737 5.963 10.7653 6.03216C10.7935 6.10132 10.8077 6.17542 10.807 6.25013C10.8063 6.32483 10.7908 6.39865 10.7612 6.46728C10.7317 6.5359 10.6888 6.59795 10.635 6.6498Z" />"##} />
                            </span>
                        </div>
                        <div class="flex-1 space-y-px">
                            <a href="#" class="font-medium text-white">"Nick Johnson"</a>
                            <div class="text-white/80">"nick@example.com"</div>
                        </div>
                        <Badge variant=BadgeVariant::Success>"New"</Badge>
                    </div>
                    <div class="absolute right-0 bottom-0 left-0 space-y-2 p-6">
                        <h3 class="text-2xl font-semibold text-white">"Author Profile"</h3>
                        <p class="text-white">
                            "Profile card showcasing the author’s avatar, name, and estimated reading time for each post."
                        </p>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard11() -> impl IntoView {
    view! {
        <div class="relative size-fit">
            <Card class="relative z-1 w-full max-w-xs">
                <CardHeader>
                    <CardTitle>"Default Card"</CardTitle>
                    <CardDescription>"This card uses the default size variant."</CardDescription>
                </CardHeader>
                <CardContent>
                    <p>
                        r#"The card component supports a size prop that defaults to "default" for standard spacing and sizing."#
                    </p>
                </CardContent>
                <CardFooter>
                    <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
                </CardFooter>
            </Card>
            <div class="bg-card rounded-lg absolute inset-4 -bottom-3 z-0 border shadow-md shadow-black/1" />
            <div class="bg-card rounded-lg absolute inset-2 -bottom-1.5 z-0 border shadow-md shadow-black/1" />
        </div>
    }
}

#[component]
pub fn CCard12() -> impl IntoView {
    let is_visible = RwSignal::new(false);
    view! {
        <Card class="mx-auto w-full max-w-xs">
            <CardHeader>
                <CardTitle>"Sign in"</CardTitle>
                <CardDescription>"Enter your email and password to access your account"</CardDescription>
            </CardHeader>
            <CardContent>
                <form on:submit=move |ev| ev.prevent_default() class="grid gap-6">
                    <FieldGroup>
                        <Field>
                            <FieldLabel html_for="email-12">"Email address"</FieldLabel>
                            <Input attr:id="email-12" r#type="email" attr:placeholder="name@example.com" attr:required="" />
                        </Field>
                        <Field>
                            <div class="flex items-center justify-between">
                                <FieldLabel html_for="password-12">"Password"</FieldLabel>
                                <a href="#" class="text-muted-foreground text-xs underline-offset-4 hover:underline">
                                    "Forgot password?"
                                </a>
                            </div>
                            <InputGroup>
                                <InputGroupInput attr:id="password-12" attr:placeholder="Password" r#type=Signal::derive(move || if is_visible.get() { "text".to_string() } else { "password".to_string() }) attr:required="" />
                                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                    <InputGroupButton size=InputGroupButtonSize::IconSm attr:aria-label=move || if is_visible.get() { "Hide password" } else { "Show password" } on:click=move |_| is_visible.set(!is_visible.get())>
                                        {move || if is_visible.get() { view! {
                                                    <Icon icon=lucide::EYE_OFF_ICON decorative=false attr:aria-hidden="true" />
                                            }.into_any() } else { view! {
                                                    <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                                        }.into_any() }}
                                    </InputGroupButton>
                                </InputGroupAddon>
                            </InputGroup>
                        </Field>
                    </FieldGroup>
                    <div class="flex flex-col gap-6">
                        <Button r#type="submit" class="w-full">"Sign in"</Button>
                        <FieldSeparator class="text-xs">"Or continue with"</FieldSeparator>
                        <Button variant=ButtonVariant::Outline class="w-full">"Github"</Button>
                    </div>
                </form>
            </CardContent>
            <CardFooter>
                <p class="text-muted-foreground w-full text-center text-xs">
                    "By clicking continue, you agree to our"
                    {" "}
                    <a href="#" class="hover:text-primary underline underline-offset-4">"Terms of Service"</a>
                </p>
            </CardFooter>
        </Card>
    }
}

#[component]
pub fn CCard13() -> impl IntoView {
    let is_open = RwSignal::new(false);
    view! {
        <Card class="relative w-full max-w-md gap-6 overflow-visible pb-1">
            <CardHeader class="flex items-center justify-between">
                <CardTitle>"3 days remaining in cycle"</CardTitle>
                <CardAction>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Billing"</Button>
                </CardAction>
            </CardHeader>
            <CardContent class=Signal::derive(move || cn!("relative space-y-5 overflow-hidden transition-all duration-500 ease-in-out", if is_open.get() { "max-h-[500px]" } else { "max-h-48" }))>
                <div class="bg-muted/60 rounded-lg space-y-3 p-4">
                    <div class="text-muted-foreground flex justify-between text-xs font-medium">
                        <span>"Included Credit"</span>
                        <span>"On-Demand Charges"</span>
                    </div>
                    <div class="flex justify-between text-lg font-bold">
                        <span>"$18.08 / $20"</span>
                        <span>"$0"</span>
                    </div>
                    <Progress value=90.0 class="h-2" />
                </div>
                <div class="flex flex-col gap-4">
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Requests"</span>
                        <span class="text-muted-foreground">"$210.84"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Active CPU"</span>
                        <span class="text-muted-foreground">"$21.95"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Events"</span>
                        <span class="text-muted-foreground">"$21.20"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Storage Usage"</span>
                        <span class="text-muted-foreground">"$20.45"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Bandwidth"</span>
                        <span class="text-muted-foreground">"$0.00"</span>
                    </div>
                </div>
                <div class=move || cn!("from-background pointer-events-none absolute inset-x-0 bottom-0 h-20 rounded-b-lg bg-linear-to-t to-transparent transition-opacity duration-300", if is_open.get() { "opacity-0" } else { "opacity-100" }) />
            </CardContent>
            <div class="absolute -bottom-4 left-1/2 -translate-x-1/2">
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm class="bg-background hover:bg-background rounded-full shadow-sm" on:click=move |_| is_open.set(!is_open.get())>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("transition-transform duration-300", if is_open.get() { "rotate-180" } else { "" })) />
                    <span class="sr-only">"Toggle card"</span>
                </Button>
            </div>
        </Card>
    }
}

#[component]
pub fn CCard14() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-xs overflow-hidden p-0">
            <CardContent class="flex flex-col items-center p-0">
                <div class="flex w-full flex-col items-center justify-center bg-linear-to-b from-fuchsia-50/80 to-transparent py-12">
                    <div class="relative mb-6">
                        <div class="absolute inset-0 scale-150 rounded-full bg-fuchsia-400/10 blur-2xl" />
                        <Icon icon=lucide::SQUARE_TERMINAL_ICON decorative=false attr:aria-hidden="true" class="relative size-16 text-fuchsia-600" stroke_width="1.5" />
                    </div>
                    <h3 class="text-foreground text-lg font-semibold">"Deployment Successful"</h3>
                    <p class="text-muted-foreground text-sm">"Your app is now live"</p>
                </div>
                <div class="w-full space-y-1 px-4 pb-6">
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5", "bg-muted/40")>
                        <span class="text-foreground text-sm font-medium">"Environment"</span>
                        <span class="text-muted-foreground text-sm">"Production"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5")>
                        <span class="text-foreground text-sm font-medium">"Region"</span>
                        <span class="text-muted-foreground text-sm">"us-east-1"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5", "bg-muted/40")>
                        <span class="text-foreground text-sm font-medium">"Version"</span>
                        <span class="text-muted-foreground text-sm">"v2.4.0"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5")>
                        <span class="text-foreground text-sm font-medium">"Status"</span>
                        <span class="text-muted-foreground text-sm">"Healthy"</span>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard15() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent class="flex flex-col gap-5">
                <div class="flex items-center justify-between gap-3">
                    <h3 class="text-muted-foreground text-sm font-medium">"Revenue"</h3>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("-me-1.5").attr("aria-label", "More options")>
                            <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-48">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                                    "Settings"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::TRIANGLE_ALERT_ICON decorative=false attr:aria-hidden="true" />
                                    "Add Alert"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::PIN_ICON decorative=false attr:aria-hidden="true" />
                                    "Pin to Dashboard"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                                    "Share"
                                </DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                    <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                                    "Remove"
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
                <div class="space-y-2.5">
                    <div class="flex items-center gap-2.5">
                        <span class="text-foreground text-2xl font-medium tracking-tight tabular-nums">
                            "$12.4k"
                        </span>
                        <Badge variant=BadgeVariant::SuccessLight>
                            <Icon icon=lucide::ARROW_UP_ICON decorative=false attr:aria-hidden="true" />
                            "12.5"
                            {"%"}
                        </Badge>
                    </div>
                    <Separator />
                    <div class="text-muted-foreground text-xs">
                        "Vs last month:"
                        {" "}
                        <span class="text-foreground font-medium tabular-nums">"$11.0k"</span>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard16() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm p-0">
            <CardContent class="p-0">
                <div class="flex items-center justify-between border-b px-3 py-2">
                    <Badge variant=BadgeVariant::Secondary>
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                        "Live"
                    </Badge>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("text-muted-foreground").attr("aria-label", "More options")>
                            <Icon icon=lucide::MORE_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="w-32" align=Align::End>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                <DropdownMenuItem>"Copy link"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
                <div class="space-y-3 p-4">
                    <div class="flex items-start justify-between gap-2">
                        <h3 class="text-sm leading-tight font-medium">"Integration name"</h3>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Installed"</Badge>
                    </div>
                    <p class="text-muted-foreground text-sm">
                        "Short description of the integration and what it does in one line."
                    </p>
                    <AvatarGroup>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="User 1" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="User 2" />
                            <AvatarFallback>"MR"</AvatarFallback>
                        </Avatar>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="User 3" />
                            <AvatarFallback>"EW"</AvatarFallback>
                        </Avatar>
                        <AvatarGroupCount class="size-6 border text-[10px]">"+3"</AvatarGroupCount>
                    </AvatarGroup>
                </div>
                <div class="border-t p-3">
                    <Button variant=ButtonVariant::Outline class="w-full">"Open"</Button>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard17() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent class="flex flex-col gap-3">
                <div class="bg-primary rounded-md [&_svg]:text-primary-foreground flex size-11 items-center justify-center [&_svg]:size-5">
                    <Icon icon=lucide::SHOPPING_BAG_ICON decorative=false attr:aria-hidden="true" />
                </div>
                <a href="#" class="text-foreground hover:text-primary block text-sm leading-tight font-medium">
                    "Recent Orders Overview"
                </a>
                <p class="text-muted-foreground text-xs leading-relaxed">
                    "Track and review all recent purchases, updates, and status changes in one place."
                </p>
                <a href="#" class="text-primary inline-flex items-center gap-1 text-xs font-medium hover:underline">
                    "View Orders"
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="size-2.5 shrink-0" />
                </a>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCard18() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <CardContent class="p-0">
                <div class="border-b px-4 py-3">
                    <div class="text-muted-foreground flex items-center gap-2 [&_svg]:size-4">
                        <Icon icon=lucide::BOOK_OPEN_ICON decorative=false attr:aria-hidden="true" />
                        <span class="text-foreground text-sm font-medium">"Documentation"</span>
                    </div>
                </div>
                <div class="space-y-3 p-4">
                    <p class="text-muted-foreground text-sm leading-relaxed">
                        "Find guides, API references, and examples to integrate with our platform."
                    </p>
                    <a href="#" class="text-primary inline-flex items-center gap-1 text-xs font-medium hover:underline">
                        <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" class="size-2.5 shrink-0" />
                        "View docs"
                    </a>
                </div>
            </CardContent>
        </Card>
    }
}
