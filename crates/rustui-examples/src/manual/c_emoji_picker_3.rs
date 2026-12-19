use leptos::prelude::*;
use rustui::*;

#[derive(Clone, PartialEq)]
struct Reaction {
    /// The toned value, so each skin tone gets a pill of its own.
    emoji: String,
    label: String,
    /// Everyone else who reacted, in the order they did.
    people: &'static [&'static str],
    mine: bool,
}

fn initial_reactions() -> Vec<Reaction> {
    let reaction = |emoji: &str, label: &str, people, mine| Reaction {
        emoji: emoji.to_string(),
        label: label.to_string(),
        people,
        mine,
    };
    vec![
        reaction("🎉", "party popper", &["Amara Okafor", "Priya Shah"], true),
        reaction("🚀", "rocket", &["Daniel Kim", "Michael Rodriguez", "Priya Shah"], false),
        reaction("👍🏽", "thumbs up, medium skin tone", &["Michael Rodriguez", "Amara Okafor"], false),
        reaction("👀", "eyes", &["Daniel Kim"], false),
    ]
}

const NO_VALUE: Option<String> = None;

/// Untoned on purpose: the row draws them in the tone picked in the footer.
const QUICK_REACTIONS: [&str; 6] = ["👍", "❤️", "😂", "🎉", "🙏", "👀"];

/// The tone goes into the name, or two pills of one emoji would announce the same thing.
fn label_of(emoji: &EmojiPickerEmoji, tone: u8) -> String {
    if tone == 0 || emoji.skins.is_none() {
        return emoji.label.clone();
    }
    let tone = DEFAULT_EMOJI_PICKER_LABELS.skin_tones[usize::from(tone)].to_lowercase();
    format!("{}, {tone} skin tone", emoji.label)
}

impl Reaction {
    fn count(&self) -> usize {
        self.people.len() + usize::from(self.mine)
    }

    /// "Amara Okafor, Priya Shah and you": you always come last.
    fn names(&self) -> String {
        let you = self.mine.then_some("you");
        let names: Vec<&str> = self.people.iter().copied().chain(you).collect();
        match names.as_slice() {
            ["you"] => "You".to_string(),
            [only] => (*only).to_string(),
            [others @ .., last] => format!("{} and {last}", others.join(", ")),
            [] => String::new(),
        }
    }
}

/// A first row in the popover, so the common reactions take one click. It goes through the picker's own `select`, so the
/// skin tone, the recent list and closing on pick behave exactly like a grid pick.
#[component]
fn QuickReactions(#[prop(into)] reactions: Signal<Vec<Reaction>>) -> impl IntoView {
    let picker = use_emoji_picker();
    let emojis = Memo::new(move |_| picker.emojis());
    let quick = move |glyph: &'static str| {
        // `None` until the data arrives, which the trigger starts fetching on hover.
        let emoji = Memo::new(move |_| find_emoji(&emojis.read(), glyph));
        let value =
            Memo::new(move |_| emoji.get().map_or_else(|| glyph.to_string(), |emoji| emoji.value(picker.skin_tone())));
        let mine = Memo::new(move |_| reactions.read().iter().any(|own| own.mine && own.emoji == value.get()));
        view! {
            <Button
                variant=Signal::derive(move || {
                    if mine.get() { ButtonVariant::Secondary } else { ButtonVariant::Ghost }
                })
                size=ButtonSize::IconSm
                attr:aria-pressed=move || mine.get().to_string()
                attr:aria-label=move || {
                    emoji.get().map_or_else(|| glyph.to_string(), |emoji| label_of(&emoji, picker.skin_tone()))
                }
                disabled=Signal::derive(move || emoji.read().is_none())
                on:click=move |_| {
                    if let Some(emoji) = emoji.get_untracked() {
                        picker.select(&emoji);
                    }
                }
            >
                <span aria-hidden="true" class="text-(length:--emoji-picker-emoji) leading-none">
                    <EmojiPickerValue value=value />
                </span>
            </Button>
        }
    };
    view! {
        <div
            role="group"
            aria-label="Quick reactions"
            class="grid auto-cols-(--emoji-picker-cell) grid-flow-col justify-start justify-items-center px-(--emoji-picker-gutter) pt-(--emoji-picker-padding)"
        >
            {QUICK_REACTIONS.map(quick).collect_view()}
        </div>
    }
}

#[component]
pub fn CEmojiPicker3() -> impl IntoView {
    let reactions = RwSignal::new(initial_reactions());
    let announcement = RwSignal::new(None::<String>);
    let row = NodeRef::<leptos::html::Div>::new();

    // One path for a pill, a quick reaction and a grid pick: reacting with an emoji you already used takes yours back, and
    // a pill nobody is left on goes away.
    let toggle = move |emoji: &str, label: &str| {
        let mut next = reactions.get_untracked();
        let mine = match next.iter_mut().find(|own| own.emoji == emoji) {
            Some(own) => {
                own.mine = !own.mine;
                own.mine
            }
            None => {
                next.push(Reaction { emoji: emoji.to_string(), label: label.to_string(), people: &[], mine: true });
                true
            }
        };
        let before = next.len();
        next.retain(|own| own.count() > 0);
        let gone = next.len() < before;
        reactions.set(next);
        announcement.set(Some(if mine {
            format!("You reacted with {label}")
        } else {
            format!("Removed your {label} reaction")
        }));
        // The pressed pill unmounts with its last reaction, and focus would fall to the page.
        if gone
            && let Some(Ok(Some(add))) =
                row.get_untracked().map(|row| row.query_selector("[data-slot=emoji-picker-trigger]"))
        {
            let add: leptos::web_sys::HtmlElement = leptos::wasm_bindgen::JsCast::unchecked_into(add);
            let _ = add.focus();
        }
    };

    let pill = move |emoji: String| {
        let own = {
            let emoji = emoji.clone();
            Memo::new(move |_| reactions.read().iter().find(|own| own.emoji == emoji).cloned())
        };
        let names = move || own.read().as_ref().map(Reaction::names);
        let label = own.get_untracked().map(|own| own.label).unwrap_or_default();
        let name = {
            let label = label.clone();
            move || {
                let count = own.read().as_ref().map_or(0, Reaction::count);
                format!("{label}, {count} {}", if count == 1 { "reaction" } else { "reactions" })
            }
        };
        let described = format!("c-emoji-picker-3-{emoji}");
        let variant = move || {
            let mine = own.read().as_ref().is_some_and(|own| own.mine);
            if mine { ButtonVariant::Default } else { ButtonVariant::Secondary }
        };
        let press = {
            let (emoji, label) = (emoji.clone(), label.clone());
            move |_| toggle(&emoji, &label)
        };
        view! {
            <Tooltip>
                <TooltipTrigger
                    render=As::button()
                        .with_class(
                            Signal::derive(move || button_variants(Some(variant()), Some(ButtonSize::Sm)).to_string()),
                        )
                        .attr("type", "button")
                        .attr("tabindex", "0")
                        .attr(
                            "aria-pressed",
                            Signal::derive(move || own.read().as_ref().is_some_and(|own| own.mine).to_string()),
                        )
                        .attr("aria-label", Signal::derive(name))
                        .attr("aria-describedby", described.clone())
                    on:click=press
                >
                    <span aria-hidden="true" class="text-sm leading-none">
                        {emoji}
                    </span>
                    <span aria-hidden="true" class="tabular-nums">
                        {move || own.read().as_ref().map(Reaction::count)}
                    </span>
                    // Tooltip text is kept from screen readers, so the names reach them through this instead.
                    <span id=described hidden>
                        {names} " reacted with " {label}
                    </span>
                </TooltipTrigger>
                <TooltipContent>{names}</TooltipContent>
            </Tooltip>
        }
    };

    view! {
        <Item variant=ItemVariant::Outline class="max-w-md">
            <ItemMedia class="self-start">
                <Avatar>
                    <AvatarImage
                        src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80"
                        alt=""
                    />
                    <AvatarFallback>"LM"</AvatarFallback>
                </Avatar>
            </ItemMedia>
            <ItemContent>
                <ItemTitle>
                    "Lucas Martin"
                    <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span>
                    <span class="text-muted-foreground font-normal">"10:42 AM"</span>
                </ItemTitle>
                <p class="text-pretty">
                    "Dark mode is live for 10% of workspaces. If error rates hold, everyone gets it on Thursday."
                </p>
                <TooltipProvider>
                    <div node_ref=row class="flex flex-wrap items-center gap-1.5 pt-2">
                        <For
                            each=move || reactions.get().into_iter().map(|own| own.emoji)
                            key=|emoji| emoji.clone()
                            children=pill
                        />
                        // Held at no value so the trigger keeps its icon instead of showing the last pick.
                        <EmojiPicker
                            value=NO_VALUE
                            label="Add reaction"
                            on_emoji_select=move |picked: EmojiPickerSelection| {
                                toggle(&picked.value, &label_of(&picked.emoji, picked.skin_tone));
                            }
                        >
                            <EmojiPickerTrigger
                                variant=ButtonVariant::Secondary
                                size=ButtonSize::IconSm
                                attr:title="Add reaction"
                            />
                            // Offset past the card's bottom edge, so the panel reads as its own surface.
                            <EmojiPickerContent side=Side::Bottom align=Align::End side_offset=20.0>
                                <QuickReactions reactions=reactions />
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
                    </div>
                </TooltipProvider>
                <p role="status" class="sr-only">
                    {announcement}
                </p>
            </ItemContent>
        </Item>
    }
}
