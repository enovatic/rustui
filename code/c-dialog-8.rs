use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDialog8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Cookie Preferences"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Cookie Preferences"</DialogTitle>
                        <DialogDescription>
                            "You can enable or disable different categories of cookies."
                        </DialogDescription>
                    </DialogHeader>
                    <div class="space-y-4">
                        <div class="flex items-center justify-between gap-4">
                            <div class="space-y-0.75">
                                <Label html_for="cookie-essential" class="text-sm font-medium">
                                    "Essential Cookies"
                                </Label>
                                <p class="text-muted-foreground text-xs">
                                    "Required for the website to function properly. Cannot be disabled."
                                </p>
                            </div>
                            <Switch id="cookie-essential" default_checked=true disabled=true />
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <div class="space-y-0.75">
                                <Label html_for="cookie-analytics" class="text-sm font-medium">
                                    "Analytics Cookies"
                                </Label>
                                <p class="text-muted-foreground text-xs">
                                    "Help us understand how visitors interact with our website."
                                </p>
                            </div>
                            <Switch id="cookie-analytics" />
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <div class="space-y-0.75">
                                <Label html_for="cookie-marketing" class="text-sm font-medium">
                                    "Marketing Cookies"
                                </Label>
                                <p class="text-muted-foreground text-xs">
                                    "Used to deliver personalized advertisements and track ad campaign performance."
                                </p>
                            </div>
                            <Switch id="cookie-marketing" />
                        </div>
                    </div>
                    <DialogFooter>
                        <Button variant=ButtonVariant::Outline>"Save Preferences"</Button>
                        <Button>"Accept All"</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
