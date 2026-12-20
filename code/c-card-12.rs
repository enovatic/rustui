use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
