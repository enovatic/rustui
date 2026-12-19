use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

#[derive(Clone)]
struct Profile {
    name: String,
    username: String,
}

#[component]
pub fn CDialog5() -> impl IntoView {
    let open = RwSignal::new(false);
    let profile = RwSignal::new(Profile { name: "Albert Einstein".into(), username: "@albert".into() });
    let save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let form = event_target(&ev);
        let Ok(data) = FormData::new_with_form(&form) else { return };
        let field = |name: &str| data.get(name).as_string().unwrap_or_default();
        profile.set(Profile { name: field("name"), username: field("username") });
        open.set(false);
    };
    view! {
        <div class="flex items-center justify-center">
            <Dialog open=open on_open_change=move |next| open.set(next)>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Custom Close Button"</DialogTrigger>
                <DialogContent class="[&>[data-slot=dialog-close]]:bg-background [&>[data-slot=dialog-close]]:-end-6 [&>[data-slot=dialog-close]]:-top-6 [&>[data-slot=dialog-close]]:size-7 [&>[data-slot=dialog-close]]:rounded-full [&>[data-slot=dialog-close]]:border [&>[data-slot=dialog-close]]:shadow-sm">
                    <DialogHeader>
                        <DialogTitle>"Edit profile"</DialogTitle>
                        <DialogDescription>
                            "Make changes to your profile here. Click save when you're done. Your profile will be updated immediately."
                        </DialogDescription>
                    </DialogHeader>
                    // The form sits inside the portaled content so Save can submit it.
                    <form on:submit=save class="contents">
                        <FieldGroup>
                            <Field>
                                <FieldLabel html_for="reui-dialog-5-name">"Name"</FieldLabel>
                                <Input
                                    attr:id="reui-dialog-5-name"
                                    attr:name="name"
                                    attr:value=profile.get_untracked().name
                                />
                            </Field>
                            <Field>
                                <FieldLabel html_for="reui-dialog-5-username">"Username"</FieldLabel>
                                <Input
                                    attr:id="reui-dialog-5-username"
                                    attr:name="username"
                                    attr:value=profile.get_untracked().username
                                />
                            </Field>
                        </FieldGroup>
                        <DialogFooter>
                            <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Cancel"</DialogClose>
                            <Button r#type="submit">"Save changes"</Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>
        </div>
    }
}
