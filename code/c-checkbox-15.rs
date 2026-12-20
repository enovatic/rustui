use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox15() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs">
            <FieldLabel class="relative p-0">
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
                    <Checkbox default_checked=true />
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
