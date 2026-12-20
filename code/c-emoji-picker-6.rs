use leptos::ev::{KeyboardEvent, SubmitEvent};
use leptos::html::Input;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Author {
    name: &'static str,
    initials: &'static str,
    avatar: &'static str,
}

#[derive(Clone)]
struct Comment {
    author: Author,
    time: &'static str,
    text: String,
}

const PRIYA: Author = Author {
    name: "Priya Shah",
    initials: "PS",
    avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
};
const LUCAS: Author = Author {
    name: "Lucas Martin",
    initials: "LM",
    avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
};
const ME: Author = Author {
    name: "Mira Stone",
    initials: "MS",
    avatar: "https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80",
};

/// Ends mid-shortcode so the suggestions already show on load.
const DRAFT: &str = "So much cleaner now :fire";
const ID: &str = "c-emoji-picker-6";
const NO_VALUE: Option<String> = None;

fn thread() -> Vec<Comment> {
    let comment = |author, time, text: &str| Comment { author, time, text: text.to_string() };
    vec![
        comment(
            PRIYA,
            "10:12 AM",
            "Moved the promo code field under the total and tightened the order summary. Ready for another look.",
        ),
        comment(LUCAS, "10:20 AM", "Pay button stays above the fold on the smallest phones now."),
    ]
}

/// The DOM counts a caret in UTF-16 units, so the text is cut the same way.
fn cut(text: &str, at: usize) -> (String, String) {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (before, after) = units.split_at(at.min(units.len()));
    (String::from_utf16_lossy(before), String::from_utf16_lossy(after))
}

fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '+' | '-')
}

/// `:` then two or more letters, right before the caret.
fn token_of(before: &str) -> Option<String> {
    let head = before.trim_end_matches(in_word);
    let word = &before[head.len()..];
    let ahead = head.strip_suffix(':')?;
    let starts = ahead.chars().next_back().is_none_or(char::is_whitespace);
    (starts && word.chars().count() >= 2).then(|| word.to_string())
}

/// A finished `:shortcode:`, converted as soon as the closing colon lands.
fn finished_code(before: &str) -> Option<&str> {
    let open = before.strip_suffix(':')?;
    let code = &open[open.rfind(':')? + 1..];
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '+' | '-');
    (!code.is_empty() && code.chars().all(plain)).then_some(code)
}

fn shortcode_of(emoji: &EmojiPickerEmoji) -> String {
    let words = || emoji.label.split_whitespace().collect::<Vec<_>>().join("_");
    format!(":{}:", emoji.shortcodes.first().cloned().unwrap_or_else(words))
}

fn sentence_case(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[component]
fn CommentRow(comment: Comment) -> impl IntoView {
    view! {
        <div class="flex gap-3">
            // An empty alt: the name sits beside the photo.
            <Avatar>
                <AvatarImage src=comment.author.avatar alt="" />
                <AvatarFallback>{comment.author.initials}</AvatarFallback>
            </Avatar>
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <div class="flex items-center gap-2 font-medium">
                    {comment.author.name}
                    <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span>
                    <span class="text-muted-foreground font-normal">{comment.time}</span>
                </div>
                <p class="text-pretty wrap-break-word">{comment.text}</p>
            </div>
        </div>
    }
}

#[component]
pub fn CEmojiPicker6() -> impl IntoView {
    // The same shared data the picker loads, fetched once for both.
    let data = use_emoji_picker_data(EmojiPickerDataOptions::default()).data;
    let comments = RwSignal::new(thread());
    let text = RwSignal::new(DRAFT.to_string());
    let caret = RwSignal::new(length(DRAFT));
    let highlight = RwSignal::new(0_usize);
    // Escape hides the list for this exact token only; the next keystroke makes a new token and the list comes back.
    let dismissed = RwSignal::new(None::<String>);
    let field = NodeRef::<Input>::new();
    let empty = Memo::new(move |_| text.read().trim().is_empty());

    let select = move |at: usize| {
        let at = u32::try_from(at).unwrap_or(u32::MAX);
        if let Some(field) = field.get_untracked() {
            let _ = field.set_selection_range(at, at);
        }
    };
    let focus = move || {
        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    };
    // The DOM caret starts at 0 while `caret` starts at the end; matching them makes a click into the field resume where
    // the draft stops.
    field.on_load(move |_| select(length(DRAFT)));

    let token = Memo::new(move |_| token_of(&cut(&text.read(), caret.get()).0));
    let suggestions = Signal::derive(move || {
        let token = token.get().filter(|token| dismissed.read().as_ref() != Some(token));
        let found = token.zip(data.get()).map(|(token, data)| search_emojis(&data.emojis, &token));
        found.unwrap_or_default().into_iter().take(5).collect::<Vec<_>>()
    });
    let active = Memo::new(move |_| {
        let suggestions = suggestions.get();
        let last = suggestions.len().checked_sub(1)?;
        Some(suggestions[highlight.get().min(last)].id.clone())
    });
    let open = Memo::new(move |_| active.read().is_some());

    let place = move |next: String, position: usize| {
        text.set(next);
        caret.set(position);
        highlight.set(0);
        // Focus now, the caret once the value is written, or the browser parks it at the end of the text.
        focus();
        request_animation_frame(move || select(position));
    };

    let accept = move |emoji: &EmojiPickerEmoji| {
        let Some(token) = token.get_untracked() else { return };
        let (before, after) = cut(&text.get_untracked(), caret.get_untracked());
        let head = &before[..before.len() - token.len() - 1];
        // The rest of the word after the caret goes with the token.
        let rest = after.trim_start_matches(in_word);
        let value = emoji.value(0);
        // Reuse a space that already follows the word instead of doubling it; either way the caret lands after the space,
        // ready for the next word.
        let space = if rest.starts_with(char::is_whitespace) { "" } else { " " };
        place(format!("{head}{value}{space}{rest}"), length(head) + length(&value) + 1);
    };

    // A pick from the picker lands at the caret. The field is blurred while the popover is open, so this writes the value
    // and the selection by hand; `return_focus` brings focus back with the caret already placed.
    let insert = move |picked: EmojiPickerSelection| {
        let Some(input) = field.get_untracked() else { return };
        let value = text.get_untracked();
        let start = input.selection_start().ok().flatten().map_or(length(&value), |at| at as usize);
        let end = input.selection_end().ok().flatten().map_or(start, |at| at as usize);
        let next = cut(&value, start).0 + &picked.value + &cut(&value, end).1;
        let position = start + length(&picked.value);
        input.set_value(&next);
        select(position);
        text.set(next);
        caret.set(position);
    };

    let post = move || {
        // An empty submit sends the user back to the field.
        if empty.get_untracked() {
            focus();
            return;
        }
        let comment = Comment { author: ME, time: "Just now", text: text.get_untracked().trim().to_string() };
        comments.update(|comments| comments.push(comment));
        dismissed.set(None);
        place(String::new(), 0);
    };

    let on_input = move |ev| {
        let value = event_target_value(&ev);
        let input = field.get_untracked();
        let position = input.and_then(|input| input.selection_start().ok().flatten());
        let position = position.map_or(length(&value), |at| at as usize);
        text.set(value.clone());
        caret.set(position);
        highlight.set(0);
        dismissed.set(None);
        let (before, after) = cut(&value, position);
        let Some(code) = finished_code(&before) else { return };
        let Some(data) = data.get_untracked() else { return };
        if let Some(emoji) = data.emojis.iter().find(|emoji| emoji.shortcodes.iter().any(|known| known == code)) {
            let head = before[..before.len() - code.len() - 2].to_string();
            let head = head + &emoji.value(0);
            let position = length(&head);
            place(head + &after, position);
        }
    };
    // The selection end, so a select-all on focus keeps the token under the caret.
    let follow_caret = move || {
        if let Some(field) = field.get_untracked() {
            caret.set(field.selection_end().ok().flatten().map_or(0, |at| at as usize));
        }
    };
    let on_keydown = move |ev: KeyboardEvent| {
        // Enter also confirms an IME composition; that one belongs to the input method.
        if ev.is_composing() {
            return;
        }
        let key = ev.key();
        // Cmd/Ctrl+Enter posts the draft as typed, list or not.
        if key == "Enter" && (ev.meta_key() || ev.ctrl_key()) {
            ev.prevent_default();
            post();
            return;
        }
        // With no list open, Enter submits and Tab leaves.
        let suggestions = suggestions.get_untracked();
        let active = active.get_untracked();
        let Some(at) = suggestions.iter().position(|emoji| Some(&emoji.id) == active.as_ref()) else { return };
        match key.as_str() {
            "ArrowDown" => highlight.set((at + 1) % suggestions.len()),
            "ArrowUp" => highlight.set((at + suggestions.len() - 1) % suggestions.len()),
            "Enter" => accept(&suggestions[at]),
            "Tab" if !ev.shift_key() => accept(&suggestions[at]),
            "Escape" => dismissed.set(token.get_untracked()),
            _ => return,
        }
        ev.prevent_default();
    };

    let part = |name: &str| format!("{ID}-{name}");
    let row = move |emoji: Arc<EmojiPickerEmoji>| {
        let own = StoredValue::new(emoji.id.clone());
        let is_active = Memo::new(move |_| own.with_value(|own| active.read().as_ref() == Some(own)));
        let hover = move |_| {
            let at = suggestions.get_untracked().iter().position(|emoji| own.with_value(|own| emoji.id == *own));
            highlight.set(at.unwrap_or_default());
        };
        let (label, shortcode, face) = (sentence_case(&emoji.label), shortcode_of(&emoji), emoji.emoji.clone());
        view! {
            <Item
                attr:id=part(&emoji.id)
                attr:role="option"
                size=ItemSize::Xs
                // Outline, not muted: bg-muted/50 all but vanishes on a tinted footer, a border reads in every style.
                variant=Signal::derive(move || {
                    if is_active.get() { ItemVariant::Outline } else { ItemVariant::Default }
                })
                attr:aria-selected=move || is_active.get().to_string()
                on:pointermove=hover
                on:click=move |_| accept(&emoji)
            >
                <ItemMedia attr:aria-hidden="true">
                    <span class="text-xl leading-none">{face}</span>
                </ItemMedia>
                <ItemContent class="min-w-0">
                    // One row on a shared baseline: the 12px shortcode centred beside the 14px name sits visibly high.
                    // Both ellipsize, and the shortcode, which repeats the name, gives way first.
                    <div class="flex min-w-0 items-baseline justify-between gap-2">
                        <ItemTitle>
                            <span class="truncate">{label}</span>
                        </ItemTitle>
                        <ItemDescription class="shrink-3">
                            <span class="block truncate">{shortcode}</span>
                        </ItemDescription>
                    </div>
                </ItemContent>
            </Item>
        }
    };
    let status = move || {
        let count = suggestions.read().len();
        (count > 0).then(|| format!("{count} emoji suggestion{}", if count == 1 { "" } else { "s" }))
    };
    let expanded = move |name: String| open.get().then_some(name);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Mobile checkout"</CardTitle>
                <CardDescription>"Design review"</CardDescription>
            </CardHeader>
            <CardContent>
                // Plain rows, not Items: an Item pads its media in from the edge the title and the composer share. A log
                // announces each comment as it lands, so a post needs no separate status region.
                <div role="log" aria-label="Comments" class="flex flex-col gap-4">
                    <For
                        each=move || comments.get().into_iter().enumerate()
                        key=|(at, _)| *at
                        children=|(_, comment)| view! { <CommentRow comment=comment /> }
                    />
                </div>
            </CardContent>
            <CardFooter>
                <form
                    on:submit=move |ev: SubmitEvent| {
                        ev.prevent_default();
                        post();
                    }
                    class="flex w-full flex-col gap-2"
                >
                    <p role="status" class="sr-only">
                        {status}
                    </p>
                    <InputGroup>
                        <InputGroupInput
                            {..node_ref::<Input, _>(field)}
                            attr:value=move || text.get()
                            prop:value=move || text.get()
                            attr:role="combobox"
                            attr:aria-expanded=move || open.get().to_string()
                            attr:aria-controls=move || expanded(part("list"))
                            attr:aria-activedescendant=move || active.get().map(|active| part(&active))
                            attr:aria-autocomplete="list"
                            attr:aria-label="Add a comment"
                            attr:placeholder="Add a comment"
                            on:input=on_input
                            on:select=move |_| follow_caret()
                            on:keyup=move |_| follow_caret()
                            on:click=move |_| follow_caret()
                            // A list left open after focus moves on reads as stuck. Coming back to an unfinished token
                            // shows it again.
                            on:blur=move |_| dismissed.set(token.get_untracked())
                            on:focus=move |_| dismissed.set(None)
                            on:keydown=on_keydown
                        />
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            // Held at no value so the trigger keeps its smiley: this button inserts. Opening it hides the
                            // suggestions, which would sit under the popover.
                            <EmojiPicker
                                value=NO_VALUE
                                label="Add emoji"
                                on_open_change=move |open: bool| {
                                    if open {
                                        dismissed.set(token.get_untracked());
                                    }
                                }
                                on_emoji_select=insert
                            >
                                <EmojiPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::IconSm />
                                // Above the field so the thread stays in view; it flips below when the page leaves no
                                // room.
                                <EmojiPickerContent
                                    side=Side::Top
                                    align=Align::End
                                    return_focus=move |()| field.get_untracked().map(Into::into)
                                />
                            </EmojiPicker>
                            // Never `disabled`: inside an InputGroup that greys out the whole field. The button fills once
                            // there is a draft.
                            <Button
                                r#type="submit"
                                variant=Signal::derive(move || {
                                    if empty.get() { ButtonVariant::Ghost } else { ButtonVariant::Default }
                                })
                                size=ButtonSize::IconSm
                                attr:aria-label="Post comment"
                                attr:aria-disabled=move || empty.get().to_string()
                            >
                                <Icon icon=lucide::SEND_ICON />
                            </Button>
                        </InputGroupAddon>
                    </InputGroup>
                    // Under the field, so the line being typed never moves when it opens. Rows are not focusable: the field
                    // keeps focus and aria-activedescendant points at one. A press would blur the field, closing the list
                    // before the click lands.
                    <Show when=move || open.get()>
                        <div
                            id=part("list")
                            role="listbox"
                            aria-label="Emoji suggestions"
                            class="flex flex-col"
                            on:pointerdown=|ev| ev.prevent_default()
                        >
                            <For each=move || suggestions.get() key=|emoji| emoji.id.clone() children=row />
                        </div>
                    </Show>
                </form>
            </CardFooter>
        </Card>
    }
}
