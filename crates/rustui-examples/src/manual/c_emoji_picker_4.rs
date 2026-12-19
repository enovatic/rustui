use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{HtmlDivElement, HtmlElement, ResizeObserver};
use rustui::icons::lucide;
use rustui::*;

/// Objects, places, food and nature make page icons. Faces read as a mood, symbols as a status and flags render as letters
/// on Windows.
const RANDOM_CATEGORIES: [&str; 5] = ["nature", "food", "travel", "activities", "objects"];

/// Rendered inside the picker for its loaded emoji and its `select`, so Random commits and closes the popover exactly like
/// a click on a cell.
#[component]
fn IconMenuTitle() -> impl IntoView {
    let picker = use_emoji_picker();
    let random = move |_| {
        let mut pool = picker.emojis();
        pool.retain(|emoji| RANDOM_CATEGORIES.contains(&emoji.category.as_str()));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
        let at = (js_sys::Math::random() * pool.len() as f64) as usize;
        if let Some(emoji) = pool.get(at) {
            picker.select(emoji);
        }
    };
    view! {
        <div class="flex items-center justify-between gap-2 px-(--emoji-picker-padding) pt-(--emoji-picker-padding)">
            <PopoverTitle attr:id="c-emoji-picker-4-title">"Icon"</PopoverTitle>
            <div class="flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=Signal::derive(move || picker.emojis().is_empty())
                    on:click=random
                >
                    "Random"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=Signal::derive(move || picker.value().is_none())
                    on:click=move |_| {
                        picker.clear();
                        picker.set_open(false);
                    }
                >
                    "Remove"
                </Button>
            </div>
        </div>
    }
}

/// Every style pads a ghost button differently, so the pull is read off the button: it puts the glyph, not the box, on the
/// title's edge.
fn align_glyph(slot: &HtmlDivElement) {
    let Some(button) = slot.first_element_child() else { return };
    let Ok(Some(mark)) = button.query_selector("svg, [data-slot=emoji-picker-value]") else { return };
    let (outer, glyph) = (button.get_bounding_client_rect(), mark.get_bounding_client_rect());
    let style = window().get_computed_style(slot).ok().flatten();
    let direction = style.and_then(|style| style.get_property_value("direction").ok());
    let inset =
        if direction.as_deref() == Some("rtl") { outer.right() - glyph.right() } else { glyph.left() - outer.left() };
    let _ = HtmlElement::style(slot).set_property("margin-inline-start", &format!("{}px", -inset));
}

#[component]
pub fn CEmojiPicker4() -> impl IntoView {
    // Preselected: the page already has a stored icon, kept as the emoji itself so it fits a plain text column.
    let icon = RwSignal::new(Some("🎯".to_string()));
    let has_icon = Memo::new(move |_| icon.read().is_some());
    let slot = NodeRef::<Div>::new();

    // The trigger stays one node across both states, and each swap resizes it.
    Effect::new(move |_| {
        let Some(slot) = slot.get() else { return };
        let Some(button) = slot.first_element_child() else { return };
        let align = Closure::<dyn Fn()>::new(move || align_glyph(&slot));
        let Ok(observer) = ResizeObserver::new(align.as_ref().unchecked_ref()) else { return };
        observer.observe(&button);
        let watch = StoredValue::new_local((observer, align));
        on_cleanup(move || watch.with_value(|(observer, _)| observer.disconnect()));
    });

    let trigger_class = move || has_icon.get().then(|| "size-18".to_string());
    let dot = || {
        view! { <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span> }
    };
    view! {
        <EmojiPicker value=icon on_value_change=move |next| icon.set(next) label="Page icon">
            <Card class="w-full max-w-xl">
                <CardHeader>
                    <Breadcrumb>
                        <BreadcrumbList>
                            <BreadcrumbItem>
                                <BreadcrumbLink attr:href="#">"Workspace"</BreadcrumbLink>
                            </BreadcrumbItem>
                            <BreadcrumbSeparator />
                            <BreadcrumbItem>
                                <BreadcrumbLink attr:href="#">"Projects"</BreadcrumbLink>
                            </BreadcrumbItem>
                            <BreadcrumbSeparator />
                            <BreadcrumbItem>
                                <BreadcrumbPage>
                                    <span class="flex items-center gap-1.5">
                                        // A fixed box, so the name stays put when the icon is removed.
                                        <span
                                            aria-hidden="true"
                                            class="flex size-4 shrink-0 items-center justify-center text-base"
                                        >
                                            <Show
                                                when=move || has_icon.get()
                                                fallback=|| {
                                                    view! {
                                                        <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                                                    }
                                                }
                                            >
                                                <EmojiPickerValue />
                                            </Show>
                                        </span>
                                        "Q4 planning"
                                    </span>
                                </BreadcrumbPage>
                            </BreadcrumbItem>
                        </BreadcrumbList>
                    </Breadcrumb>
                </CardHeader>
                <Separator />
                <CardContent>
                    <div class="flex flex-col gap-5">
                        <div class="flex flex-col gap-3">
                            // One 72px row for both states, so the title never moves.
                            <div node_ref=slot class="-ms-1.5 flex h-18 items-end">
                                // One trigger for both states, so the popover keeps its anchor and focus its target.
                                <EmojiPickerTrigger
                                    variant=ButtonVariant::Ghost
                                    size=Signal::derive(move || {
                                        if has_icon.get() { ButtonSize::Icon } else { ButtonSize::Sm }
                                    })
                                    class=Signal::derive(trigger_class)
                                    label=Signal::derive(move || (!has_icon.get()).then(|| "Add icon".to_string()))
                                >
                                    <Show
                                        when=move || has_icon.get()
                                        fallback=|| {
                                            view! {
                                                <Icon icon=lucide::SMILE_PLUS_ICON attr:data-icon="inline-start" />
                                                "Add icon"
                                            }
                                        }
                                    >
                                        <span class="text-6xl">
                                            <EmojiPickerValue />
                                        </span>
                                    </Show>
                                </EmojiPickerTrigger>
                            </div>
                            <div class="flex flex-col gap-2">
                                <h2 class="text-3xl font-semibold tracking-tight">"Q4 planning"</h2>
                                <p class="text-muted-foreground">"Goals, owners and launch dates for the quarter."</p>
                            </div>
                        </div>
                        // Each item leads with its dot and the row is pulled out by dot plus gap, so the clip hides only
                        // the dot that starts a line.
                        <div class="overflow-x-clip">
                            <div class="text-muted-foreground -ms-3.5 flex flex-wrap items-center gap-x-2.5 gap-y-2">
                                <div class="flex items-center gap-2.5">
                                    {dot()} <div class="flex items-center gap-2">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage
                                                src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80"
                                                alt=""
                                            />
                                            <AvatarFallback>"AO"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-foreground font-medium">"Amara Okafor"</span>
                                    </div>
                                </div>
                                <div class="flex items-center gap-2.5">
                                    {dot()} <ShadcnBadge variant=ShadcnBadgeVariant::Secondary>"On track"</ShadcnBadge>
                                </div>
                                <div class="flex items-center gap-2.5">
                                    {dot()} <span>"Edited 2 days ago"</span>
                                </div>
                            </div>
                        </div>
                    </div>
                </CardContent>
            </Card>
            <EmojiPickerContent align=Align::Start labelled_by="c-emoji-picker-4-title">
                <IconMenuTitle />
                <EmojiPickerHeader>
                    <EmojiPickerSearch />
                </EmojiPickerHeader>
                <EmojiPickerCategories />
                <EmojiPickerList />
                <EmojiPickerFooter>
                    <EmojiPickerPreview />
                    <EmojiPickerSkinTone />
                </EmojiPickerFooter>
            </EmojiPickerContent>
        </EmojiPicker>
    }
}
