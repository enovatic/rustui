use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

/// Remplace l'appel au serveur : répond au bout de deux secondes.
async fn deploy() -> Result<String, oneshot::Canceled> {
    let (answer, answered) = oneshot::channel();
    set_timeout(move || drop(answer.send("production".to_string())), Duration::from_secs(2));
    answered.await
}

#[component]
pub fn CSonner7() -> impl IntoView {
    let on_deploy = move |_| {
        toast::promise(deploy(), toast::loading("Deploying to production..."), |answer| match answer {
            Ok(name) => toast::success(format!("Deployed to {name} successfully")),
            Err(_) => toast::error("Deployment failed. Please try again."),
        });
    };
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=on_deploy variant=ButtonVariant::Outline class="w-fit">
                "Deploy"
            </Button>
        </div>
    }
}
