use leptos::html::{P, Textarea as TextareaElement};
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

/// The tabs a kudos note needs. Nature, food, travel and flags leave the browse view only: search still reaches every emoji
/// the filter keeps.
const CATEGORIES: [&str; 6] = ["recent", "smileys", "people", "activities", "objects", "symbols"];

/// Hexcodes kept out of a workplace recognition tool.
const BLOCKED: [&str; 6] = ["1F346", "1F351", "1F4A9", "1F595", "1F52B", "1F92C"];

const NO_VALUE: Option<String> = None;

fn allowed(emoji: Arc<EmojiPickerEmoji>) -> bool {
    !BLOCKED.contains(&emoji.id.as_str())
}

/// Brackets and quotes that open, skin tones, and the marks that end an emoji sequence.
fn sits_flush(c: char) -> bool {
    let opens = matches!(c, '(' | '[' | '{' | '‚' | '„' | '«' | '‹' | '‘' | '’' | '‛' | '“' | '‟');
    let emoji = matches!(c, '\u{1f000}'..='\u{1faff}' | '\u{2190}'..='\u{2bff}' | '\u{a9}' | '\u{ae}');
    let mark = matches!(c, '\u{fe0f}' | '\u{20e3}' | '\u{e007f}');
    c.is_whitespace() || opens || emoji || mark
}

#[component]
pub fn CEmojiPicker7() -> impl IntoView {
    let note = RwSignal::new(String::new());
    let sent = RwSignal::new(false);
    let field = NodeRef::<TextareaElement>::new();
    let confirmation = NodeRef::<P>::new();

    // A blurred textarea keeps its selection, so the pick lands at the caret, spaced off the words beside it: a space goes
    // after a word or a sentence mark, never after another emoji, and before a word, never before a comma.
    let insert = move |picked: EmojiPickerSelection| {
        let Some(field) = field.get_untracked() else { return };
        let value: Vec<u16> = field.value().encode_utf16().collect();
        let start = field.selection_start().ok().flatten().map_or(value.len(), |at| at as usize);
        let end = field.selection_end().ok().flatten().map_or(start, |at| at as usize);
        let before = String::from_utf16_lossy(&value[..start]);
        let after = String::from_utf16_lossy(&value[end..]);
        let lead = if before.chars().last().is_some_and(|c| !sits_flush(c)) { " " } else { "" };
        let trail = if after.chars().next().is_some_and(char::is_alphanumeric) { " " } else { "" };
        let written = start + lead.len() + picked.value.encode_utf16().count();
        let caret = u32::try_from(written).unwrap_or(u32::MAX);
        let next = format!("{before}{lead}{}{trail}{after}", picked.value);
        field.set_value(&next);
        let _ = field.set_selection_range(caret, caret);
        note.set(next);
    };

    // Send unmounts with the composer, so focus moves to the confirmation instead of falling back to the page.
    let send = move |_| {
        sent.set(true);
        request_animation_frame(move || {
            if let Some(confirmation) = confirmation.get_untracked() {
                let _ = confirmation.focus();
            }
        });
    };
    // Undo brings the draft back untouched, caret at the end.
    let undo = move |_| {
        sent.set(false);
        request_animation_frame(move || {
            if let Some(field) = field.get_untracked() {
                let _ = field.focus();
                let end = field.value().encode_utf16().count().try_into().unwrap_or(u32::MAX);
                let _ = field.set_selection_range(end, end);
            }
        });
    };

    let entry = move || {
        view! {
            <Item variant=ItemVariant::Muted>
                <ItemMedia class="self-start">
                    <Avatar>
                        <AvatarImage
                            src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80"
                            alt=""
                        />
                        <AvatarFallback>"MS"</AvatarFallback>
                    </Avatar>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>
                        "Mira Stone"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span>
                        <span class="text-muted-foreground font-normal">"Just now"</span>
                    </ItemTitle>
                    // Not ItemDescription, which clamps to two lines: this is where the sender reads back the note.
                    <p class="wrap-break-word whitespace-pre-wrap">{move || note.get().trim().to_string()}</p>
                </ItemContent>
            </Item>
        }
    };
    let composer = move || {
        view! {
            <Textarea
                {..node_ref::<TextareaElement, _>(field)}
                prop:defaultValue=move || note.get()
                prop:value=move || note.get()
                on:input=move |ev| note.set(event_target_value(&ev))
                attr:placeholder="Write a note for Daniel"
                attr:aria-label="Kudos for Daniel Kim"
            />
        }
    };
    let posted = move || {
        view! {
            // Undo sits away from where Send was, so a double click cannot send and take it back.
            <div class="flex items-center">
                <p
                    node_ref=confirmation
                    tabindex="-1"
                    class="text-muted-foreground flex items-center gap-2 outline-none"
                >
                    <Icon icon=lucide::CIRCLE_CHECK_ICON class="size-4" />
                    "Posted in #platform"
                </p>
                <Button variant=ButtonVariant::Link on:click=undo>
                    "Undo"
                </Button>
            </div>
        }
    };
    let actions = move || {
        view! {
            <div class="flex w-full items-center justify-between gap-2">
                <p class="text-muted-foreground">"Posts to #platform"</p>
                <div class="flex items-center gap-2">
                    // Emoji 14 and older, so every laptop in the company draws them, minus the blocklist.
                    <EmojiPicker
                        value=NO_VALUE
                        label="Add emoji"
                        categories=CATEGORIES
                        emoji_version=14.0
                        filter=allowed
                        on_emoji_select=insert
                    >
                        <EmojiPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::Icon />
                        <EmojiPickerContent
                            side=Side::Bottom
                            align=Align::End
                            return_focus=move |()| field.get_untracked().map(Into::into)
                        />
                    </EmojiPicker>
                    <Button disabled=Signal::derive(move || note.read().trim().is_empty()) on:click=send>
                        "Send kudos"
                    </Button>
                </div>
            </div>
        }
    };
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                // CardHeader is a grid that adds a second row once it holds a description, so the wrapper spans both.
                <div class="row-span-2 flex items-center gap-3">
                    <Avatar size=AvatarSize::Lg>
                        <AvatarImage
                            src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80"
                            alt=""
                        />
                        <AvatarFallback>"DK"</AvatarFallback>
                    </Avatar>
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <CardTitle>"Kudos for Daniel Kim"</CardTitle>
                        <CardDescription>"Staff engineer, Platform"</CardDescription>
                    </div>
                </div>
            </CardHeader>
            <CardContent>
                {move || if sent.get() { entry().into_any() } else { composer().into_any() }}
            </CardContent>
            <CardFooter>{move || if sent.get() { posted().into_any() } else { actions().into_any() }}</CardFooter>
            // Mounted from the start, so a screen reader is already watching it when the text arrives.
            <p role="status" class="sr-only">
                {move || sent.get().then_some("Kudos for Daniel Kim posted in #platform")}
            </p>
        </Card>
    }
}
