use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating9() -> impl IntoView {
    let rating = RwSignal::new(0);
    let review = RwSignal::new("".to_string());
    view! {
        <Card class="mx-auto w-full max-w-xs">
            <CardContent class="space-y-5">
                <div class="flex flex-col items-center gap-3">
                    <h3 class="text-sm font-semibold">"Write a Review"</h3>
                    <Rating rating=Signal::derive(move || f64::from(rating.get())) on_rating_change=move |next| rating.set(next) editable=true />
                    {move || (rating.get() > 0).then(|| view! {
                            <p class="text-muted-foreground text-xs">
                                {move || if rating.get() <= 2 { "We're sorry to hear that" } else if rating.get() <= 3 { "Thanks for your feedback" } else { "Glad you enjoyed it!" }}
                            </p>
                    })}
                </div>
                <div class="space-y-2">
                    <Label html_for="review-text" class="text-sm">"Your review"</Label>
                    <Textarea attr:id="review-text" prop:value=move || review.get() on:input=move |ev| review.set(event_target_value(&ev)) attr:placeholder="Tell us what you think..." attr:rows="3">
                        {move || review.get()}
                    </Textarea>
                </div>
                <Button disabled=Signal::derive(move || rating.get() == 0) size=ButtonSize::Sm class="w-full">
                    "Submit Review"
                </Button>
            </CardContent>
        </Card>
    }
}
