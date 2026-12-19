// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/rating (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating1() -> impl IntoView {
    view! {
        <Rating rating=4.0 />
    }
}

#[component]
pub fn CRating2() -> impl IntoView {
    view! {
        <Rating rating=3.5 />
    }
}

#[component]
pub fn CRating3() -> impl IntoView {
    view! {
        <Rating rating=4.5 show_value=true />
    }
}

#[component]
pub fn CRating4() -> impl IntoView {
    let product_rating = RwSignal::new(0);
    view! {
        <div class="space-y-8">
            <Rating rating=Signal::derive(move || f64::from(product_rating.get())) editable=true on_rating_change=move |next| {
                    product_rating.set(next);
                    toast::success("Rated {rating} out of 5").description(format!("Rated {} out of 5", next)).show();
                } show_value=true />
        </div>
    }
}

#[component]
pub fn CRating5() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <Rating rating=4.0 size=RatingSize::Sm />
            <Rating rating=4.0 />
            <Rating rating=4.0 size=RatingSize::Lg />
        </div>
    }
}

#[component]
pub fn CRating6() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs space-y-4">
            <div class="flex flex-col items-center gap-2">
                <span class="text-3xl font-semibold">"4.6"</span>
                <Rating rating=4.6 size=RatingSize::Sm />
                <span class="text-muted-foreground text-xs">"Based on 200 reviews"</span>
            </div>
            <Separator />
            <div class="space-y-2">
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"5"</span>
                    <Progress value=62.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"124"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"4"</span>
                    <Progress value=22.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"45"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"3"</span>
                    <Progress value=9.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"18"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"2"</span>
                    <Progress value=4.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"8"</span>
                </div>
                <div class="flex items-center gap-3 text-sm">
                    <span class="text-muted-foreground w-3 text-right text-xs">"1"</span>
                    <Progress value=3.0 class="flex-1 **:data-[slot=progress-indicator]:bg-yellow-400 **:data-[slot=progress-track]:h-1.5" />
                    <span class="text-muted-foreground w-7 text-right text-xs">"5"</span>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn CRating8() -> impl IntoView {
    let selected = RwSignal::new(None::<i32>);
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col items-center gap-3">
            <p class="text-sm font-medium">"How was your experience?"</p>
            <div class="flex gap-2">
                <button type="button" on:click=move |_| selected.set(Some(1)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(1) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😞"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(2)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(2) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😕"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(3)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(3) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😐"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(4)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(4) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😊"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(5)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(5) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "🤩"
                </button>
            </div>
            {move || (selected.get().is_some()).then(|| view! {
                    <p class="text-muted-foreground text-sm">
                        {move || if selected.get() == Some(1) { Some("Terrible") } else if selected.get() == Some(2) { Some("Bad") } else if selected.get() == Some(3) { Some("Okay") } else if selected.get() == Some(4) { Some("Good") } else if selected.get() == Some(5) { Some("Amazing") } else { None }}
                    </p>
            })}
        </div>
    }
}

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
