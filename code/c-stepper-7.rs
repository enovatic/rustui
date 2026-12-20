use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper7() -> impl IntoView {
    let current_step = RwSignal::new(2);
    view! {
        <Stepper value=current_step on_value_change=move |next| current_step.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            }) class="w-full max-w-xl space-y-8">
            <StepperNav class="gap-3">
                <StepperItem step=1 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-2.5">
                        <StepperIndicator class="data-[state=inactive]:border-border data-[state=inactive]:text-muted-foreground data-[state=completed]:bg-success size-8 border-2 data-[state=completed]:text-white data-[state=inactive]:bg-transparent">
                            <Icon icon=lucide::BOOK_USER_ICON class="size-4" />
                        </StepperIndicator>
                        <div class="flex flex-col items-start gap-1">
                            <div class="text-muted-foreground text-[10px] font-semibold uppercase">
                                "Step "
                                {"1"}
                            </div>
                            <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start text-base font-semibold">
                                "User Details"
                            </StepperTitle>
                            <div>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::PrimaryLight class="hidden group-data-[state=active]/step:inline-flex">
                                    "In Progress"
                                </Badge>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm class="hidden group-data-[state=completed]/step:inline-flex">
                                    "Completed"
                                </Badge>
                                <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="text-muted-foreground hidden group-data-[state=inactive]/step:inline-flex">
                                    "Pending"
                                </Badge>
                            </div>
                        </div>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-success absolute inset-x-0 start-9 top-4 m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=2 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-2.5">
                        <StepperIndicator class="data-[state=inactive]:border-border data-[state=inactive]:text-muted-foreground data-[state=completed]:bg-success size-8 border-2 data-[state=completed]:text-white data-[state=inactive]:bg-transparent">
                            <Icon icon=lucide::CREDIT_CARD_ICON class="size-4" />
                        </StepperIndicator>
                        <div class="flex flex-col items-start gap-1">
                            <div class="text-muted-foreground text-[10px] font-semibold uppercase">
                                "Step "
                                {"2"}
                            </div>
                            <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start text-base font-semibold">
                                "Payment Info"
                            </StepperTitle>
                            <div>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::PrimaryLight class="hidden group-data-[state=active]/step:inline-flex">
                                    "In Progress"
                                </Badge>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm class="hidden group-data-[state=completed]/step:inline-flex">
                                    "Completed"
                                </Badge>
                                <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="text-muted-foreground hidden group-data-[state=inactive]/step:inline-flex">
                                    "Pending"
                                </Badge>
                            </div>
                        </div>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-success absolute inset-x-0 start-9 top-4 m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=3 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-2.5">
                        <StepperIndicator class="data-[state=inactive]:border-border data-[state=inactive]:text-muted-foreground data-[state=completed]:bg-success size-8 border-2 data-[state=completed]:text-white data-[state=inactive]:bg-transparent">
                            <Icon icon=lucide::LOCK_ICON class="size-4" />
                        </StepperIndicator>
                        <div class="flex flex-col items-start gap-1">
                            <div class="text-muted-foreground text-[10px] font-semibold uppercase">
                                "Step "
                                {"3"}
                            </div>
                            <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start text-base font-semibold">
                                "Auth OTP"
                            </StepperTitle>
                            <div>
                                <Badge size=BadgeSize::Sm variant=BadgeVariant::PrimaryLight class="hidden group-data-[state=active]/step:inline-flex">
                                    "In Progress"
                                </Badge>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm class="hidden group-data-[state=completed]/step:inline-flex">
                                    "Completed"
                                </Badge>
                                <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="text-muted-foreground hidden group-data-[state=inactive]/step:inline-flex">
                                    "Pending"
                                </Badge>
                            </div>
                        </div>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "User Details"
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Payment Info"
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Auth OTP"
                    {" content"}
                </StepperContent>
            </StepperPanel>
            <div class="flex items-center justify-between gap-2.5">
                <Button variant=ButtonVariant::Outline on:click=move |_| current_step.set(current_step.get() - 1) disabled=Signal::derive(move || current_step.get() == 1)>
                    "Previous"
                </Button>
                <Button variant=ButtonVariant::Outline on:click=move |_| current_step.set(current_step.get() + 1) disabled=Signal::derive(move || current_step.get() == 3)>
                    "Next"
                </Button>
            </div>
        </Stepper>
    }
}
