use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPopover11() -> impl IntoView {
    let current_step = RwSignal::new(0);
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    <Icon icon=lucide::COMPASS_ICON decorative=false attr:aria-hidden="true" />
                    "Feature Tour"
                </PopoverTrigger>
                <PopoverContent class="w-72 gap-2 px-3 pt-3 pb-2" side=Side::Top side_offset=8.0>
                    <div class="space-y-2">
                        <p class="leading-tight font-medium">
                            {move || if current_step.get() == 0 { "Invite Your Team" } else if current_step.get() == 1 { "Create a Project" } else if current_step.get() == 2 { "Connect Integrations" } else { "Set Up Notifications" }}
                        </p>
                        <p class="text-muted-foreground">
                            {move || if current_step.get() == 0 { "Add team members by email to collaborate on projects in real time. Assign roles and manage permissions from the team settings." } else if current_step.get() == 1 { "Set up your first project with a name, description, and timeline. Choose from templates or start from scratch." } else if current_step.get() == 2 { "Link tools like GitHub, Slack, and Figma to streamline your workflow and keep everything in sync." } else { "Customize which events trigger alerts — mentions, due dates, status changes, and deployment updates." }}
                        </p>
                    </div>
                    <div class="flex items-center justify-between">
                        <span class="text-muted-foreground">
                            {move || (current_step.get() + 1).to_string()}
                            " of "
                            {"4"}
                        </span>
                        <div class="flex gap-0.5">
                            <Button attr:aria-label="Previous step" class="size-6" disabled=Signal::derive(move || current_step.get() == 0) on:click=move |_| { if current_step.get() > 0 { current_step.set(current_step.get() - 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                            <Button attr:aria-label="Next step" class="size-6" disabled=Signal::derive(move || current_step.get() == 3) on:click=move |_| { if current_step.get() < 3 { current_step.set(current_step.get() + 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
