use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CPopover10() -> impl IntoView {
    let volume = RwSignal::new(vec![75.0]);
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                </PopoverTrigger>
                <PopoverContent class="w-72 gap-0 p-0" align=Align::End>
                    <div class="border-b p-3">
                        <h4 class="m-0 font-medium">"Quick Settings"</h4>
                        <p class="text-muted-foreground">"Adjust your preferences."</p>
                    </div>
                    <div class="space-y-3 p-3 pb-4">
                        <div class="flex items-center justify-between">
                            <label for="qs-dark">"Dark Mode"</label>
                            <Switch id="qs-dark" />
                        </div>
                        <div class="flex items-center justify-between">
                            <label for="qs-notif">"Notifications"</label>
                            <Switch id="qs-notif" default_checked=true />
                        </div>
                        <div class="space-y-2">
                            <div class="flex items-center justify-between">
                                <label>"Volume"</label>
                                <span class="text-muted-foreground">{move || volume.with(|volume| volume[0])} "%"</span>
                            </div>
                            <Slider
                                value=volume
                                on_value_change=move |next| volume.set(next)
                                max=100.0
                                step=1.0
                            />
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
