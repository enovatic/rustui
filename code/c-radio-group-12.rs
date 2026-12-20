use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup12() -> impl IntoView {
    view! {
        <RadioGroup default_value="emma" class="w-full max-w-xs">
            <FieldLabel html_for="emma-wilson" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldTitle class="flex items-center gap-2">
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?q=80&w=150&h=150&auto=format&fit=crop" alt="Emma Wilson" />
                            <AvatarFallback>"EW"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col items-start">
                            <span class="text-sm font-semibold">"Emma Wilson"</span>
                            <span class="text-muted-foreground text-xs">"@emmawilson"</span>
                        </div>
                    </FieldTitle>
                    <RadioGroupItem value="emma" id="emma-wilson" />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="john-doe" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldTitle class="flex items-center gap-2">
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1507003211169-0a1dd7228f2d?q=80&w=150&h=150&auto=format&fit=crop" alt="John Doe" />
                            <AvatarFallback>"JD"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col items-start">
                            <span class="text-sm font-semibold">"John Doe"</span>
                            <span class="text-muted-foreground text-xs">"@johndoe"</span>
                        </div>
                    </FieldTitle>
                    <RadioGroupItem value="john" id="john-doe" />
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}
