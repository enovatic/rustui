use leptos::ev::KeyboardEvent;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Author {
    name: &'static str,
    initials: &'static str,
    avatar: &'static str,
}

#[derive(Clone, PartialEq)]
struct Post {
    author: Author,
    time: &'static str,
    text: String,
}

const AMARA: Author = Author {
    name: "Amara Okafor",
    initials: "AO",
    avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
};
const MICHAEL: Author = Author {
    name: "Michael Rodriguez",
    initials: "MR",
    avatar: "https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80",
};
const DANIEL: Author = Author {
    name: "Daniel Kim",
    initials: "DK",
    avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
};
const PRIYA: Author = Author {
    name: "Priya Shah",
    initials: "PS",
    avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
};
const ME: Author = Author {
    name: "Mira Stone",
    initials: "MS",
    avatar: "https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80",
};

const NO_VALUE: Option<String> = None;
const WORKSPACE: &str = "northwind";

/// Inline SVG so the example ships no image files. In an app these are the workspace's uploads, and any image URL works as
/// `src`. Labels of 4 letters are fitted to 44 of the 64 units, so a wider system font cannot push them into the corners.
fn glyph(text: &str, color: &str, size: f64) -> String {
    let fitted = if text.len() >= 4 { r#" textLength="44" lengthAdjust="spacingAndGlyphs""# } else { "" };
    let y = 32.0 + size * 0.35;
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="16" fill="{color}"/><text x="32" y="{y}" font-family="system-ui,sans-serif" font-size="{size}" font-weight="800" letter-spacing="-0.5" fill="#fff" text-anchor="middle"{fitted}>{text}</text></svg>"##
    );
    let encoded = svg.bytes().fold(String::new(), |encoded, byte| match byte {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
            encoded + char::from(byte).encode_utf8(&mut [0; 4])
        }
        _ => encoded + &format!("%{byte:02X}"),
    });
    format!("data:image/svg+xml,{encoded}")
}

/// The workspace logo replaces the default sparkle, the way Discord marks each server's set.
fn workspace() -> EmojiPickerCustomCategory {
    let logo = || view! { <img src=glyph("N", "#4f46e5", 40.0) alt="" width="16" height="16" class="size-4" /> };
    EmojiPickerCustomCategory {
        id: WORKSPACE.to_string(),
        label: "Northwind Labs".to_string(),
        icon: Some(logo.into()),
    }
}

/// Two full rows of the default 8 columns. The id doubles as the shortcode: `:lgtm:`. Where the tile prints another word,
/// that word is a second shortcode; a tag ranks below a name match.
fn team_emoji() -> Vec<EmojiPickerCustomEmoji> {
    let emoji = |id: &str, label: &str, text: &str, color: &str, word: &str, tags: &[&str]| EmojiPickerCustomEmoji {
        id: id.to_string(),
        label: label.to_string(),
        src: glyph(text, color, 18.0),
        tags: tags.iter().map(ToString::to_string).collect(),
        shortcodes: [id, word].iter().filter(|code| !code.is_empty()).map(ToString::to_string).collect(),
        category: Some(WORKSPACE.to_string()),
    };
    vec![
        emoji("lgtm", "Looks good to me", "LGTM", "#16a34a", "", &[]),
        emoji("shipit", "Ship it", "SHIP", "#7c3aed", "ship", &[]),
        emoji("plusone", "Plus one", "+1", "#2563eb", "", &["+1", "agree", "yes"]),
        emoji("wip", "Work in progress", "WIP", "#d97706", "", &[]),
        emoji("blocked", "Blocked", "STOP", "#dc2626", "stop", &[]),
        emoji("ty", "Thank you", "TY", "#db2777", "", &["thanks"]),
        emoji("ack", "Acknowledged", "ACK", "#475569", "", &[]),
        emoji("hotfix", "Hotfix", "FIX", "#ea580c", "fix", &[]),
        emoji("nit", "Nitpick", "NIT", "#0891b2", "", &[]),
        emoji("sync", "Let's sync", "SYNC", "#65a30d", "", &[]),
        emoji("revert", "Revert", "UNDO", "#c026d3", "undo", &[]),
        emoji("live", "Live in production", "LIVE", "#0284c7", "", &["deployed"]),
        emoji("brb", "Be right back", "BRB", "#ca8a04", "", &[]),
        emoji("looking", "Taking a look", "LOOK", "#0d9488", "look", &["eyes"]),
        emoji("help", "Need a hand", "HELP", "#e11d48", "", &[]),
        emoji("qa", "Ready for QA", "QA", "#9333ea", "", &[]),
    ]
}

/// Custom emoji travel as `:shortcode:` in the stored text and become images on render, the way Slack and Discord keep
/// them. `h-lh` fills the line box each style sets, so the line keeps its height.
fn render_text(text: &str, team: &[EmojiPickerCustomEmoji]) -> AnyView {
    let mut parts = Vec::new();
    let mut rest = text;
    let found = |rest: &str| {
        let codes = team.iter().filter_map(|emoji| {
            let code = format!(":{}:", emoji.id);
            Some((rest.find(&code)?, code, emoji.clone()))
        });
        codes.min_by_key(|(at, ..)| *at)
    };
    while let Some((at, code, emoji)) = found(rest) {
        let end = at + code.len();
        parts.push(rest[..at].to_string().into_any());
        parts.push(
            view! {
                <img
                    src=emoji.src
                    alt=emoji.label
                    title=code
                    width="20"
                    height="20"
                    class="inline-block h-lh w-auto align-top"
                />
            }
            .into_any(),
        );
        rest = &rest[end..];
    }
    if !rest.is_empty() {
        parts.push(rest.to_string().into_any());
    }
    parts.into_any()
}

fn replies() -> Vec<Post> {
    vec![
        Post { author: MICHAEL, time: "9:48 AM", text: "Pinned the payment mock :hotfix:".to_string() },
        Post { author: DANIEL, time: "9:52 AM", text: "Green on all three browsers :lgtm:".to_string() },
        Post { author: PRIYA, time: "9:55 AM", text: "Release notes are merged :ty: :plusone:".to_string() },
    ]
}

#[component]
fn PostItem(post: Post, #[prop(optional)] variant: ItemVariant) -> impl IntoView {
    let team = expect_context::<StoredValue<Vec<EmojiPickerCustomEmoji>>>();
    let text = team.with_value(|team| render_text(&post.text, team));
    view! {
        <Item variant=variant>
            <ItemMedia class="self-start">
                <Avatar>
                    <AvatarImage src=post.author.avatar alt="" />
                    <AvatarFallback>{post.author.initials}</AvatarFallback>
                </Avatar>
            </ItemMedia>
            <ItemContent>
                <ItemTitle>
                    {post.author.name}
                    <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span>
                    <span class="text-muted-foreground font-normal">{post.time}</span>
                </ItemTitle>
                // Not ItemDescription, which clamps to two lines: a thread shows every message whole.
                <p class="text-pretty wrap-break-word">{text}</p>
            </ItemContent>
        </Item>
    }
}

#[component]
pub fn CEmojiPicker5() -> impl IntoView {
    let team = StoredValue::new(team_emoji());
    provide_context(team);
    let posts = RwSignal::new(replies());
    let text = RwSignal::new(String::new());
    let input = NodeRef::<Input>::new();
    let empty = Memo::new(move |_| text.read().trim().is_empty());

    // A blurred input keeps its selection, so the shortcode replaces it and the caret lands after it. Padding it with
    // spaces keeps it a token of its own: in `at 10:30:ty:` the time would swallow the opening colon.
    let insert = move |picked: EmojiPickerSelection| {
        let Some(field) = input.get_untracked() else { return };
        let value: Vec<u16> = field.value().encode_utf16().collect();
        let start = field.selection_start().ok().flatten().map_or(value.len(), |at| at as usize);
        let end = field.selection_end().ok().flatten().map_or(start, |at| at as usize);
        let before = String::from_utf16_lossy(&value[..start]);
        let after = String::from_utf16_lossy(&value[end..]);
        let lead = if before.is_empty() || before.ends_with(' ') { "" } else { " " };
        let (trail, skip) = if after.starts_with(' ') { ("", 1) } else { (" ", 0) };
        let chunk = format!("{lead}{}{trail}", picked.value);
        let caret = u32::try_from(start + chunk.encode_utf16().count() + skip).unwrap_or(u32::MAX);
        let next = format!("{before}{chunk}{after}");
        field.set_value(&next);
        let _ = field.set_selection_range(caret, caret);
        text.set(next);
    };

    let send = move || {
        if empty.get_untracked() {
            return;
        }
        let reply = Post { author: ME, time: "Just now", text: text.get_untracked().trim().to_string() };
        posts.update(|posts| posts.push(reply));
        text.set(String::new());
        if let Some(input) = input.get_untracked() {
            let _ = input.focus();
        }
    };

    let root = Post {
        author: AMARA,
        time: "9:36 AM",
        text: "Release candidate is on staging :shipit: and one flaky checkout spec is left :wip:".to_string(),
    };
    let count = move || posts.read().len();
    let categories: Vec<&str> = [WORKSPACE, "recent"].into_iter().chain(EMOJI_PICKER_CATEGORIES).collect();
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Release 4.2"</CardTitle>
                <CardDescription>"#release-train"</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-3">
                    <PostItem post=root variant=ItemVariant::Muted />
                    <div class="flex flex-col gap-1">
                        <div class="flex items-center gap-3">
                            <span class="text-muted-foreground shrink-0 text-xs">
                                {count} " " {move || if count() == 1 { "reply" } else { "replies" }}
                            </span>
                            // Separator is shrink-0 at full width, so a wrapper gives it the room the label leaves.
                            <div class="flex-1">
                                <Separator />
                            </div>
                        </div>
                        // A log announces each reply as it lands, so a send needs no separate status region.
                        <div role="log" aria-label="Replies" class="flex flex-col">
                            <For
                                each=move || posts.get().into_iter().enumerate()
                                key=|(at, _)| *at
                                children=|(_, post)| view! { <PostItem post=post /> }
                            />
                        </div>
                    </div>
                </div>
            </CardContent>
            <CardFooter>
                <InputGroup>
                    <InputGroupInput
                        {..node_ref::<Input, _>(input)}
                        attr:value=move || text.get()
                        prop:value=move || text.get()
                        on:input=move |ev| text.set(event_target_value(&ev))
                        on:keydown=move |ev: KeyboardEvent| {
                            if ev.key() == "Enter" && !ev.is_composing() {
                                send();
                            }
                        }
                        attr:placeholder="Reply"
                        attr:aria-label="Reply to thread"
                    />
                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                        // Recent picks are kept per workspace: another workspace's `:shortcode:` means nothing here.
                        <EmojiPicker
                            value=NO_VALUE
                            label="Add emoji"
                            custom_emojis=team.get_value()
                            custom_categories=vec![workspace()]
                            categories=categories
                            recent_storage_key="northwind-emoji-recent"
                            on_emoji_select=insert
                        >
                            <EmojiPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::IconSm />
                            <EmojiPickerContent
                                side=Side::Top
                                align=Align::End
                                return_focus=move |()| input.get_untracked().map(Into::into)
                            />
                        </EmojiPicker>
                        // Never `disabled`: inside an InputGroup that greys out the whole field.
                        <Button
                            variant=Signal::derive(move || {
                                if empty.get() { ButtonVariant::Ghost } else { ButtonVariant::Default }
                            })
                            size=ButtonSize::IconSm
                            attr:aria-label="Send reply"
                            attr:aria-disabled=move || empty.get().to_string()
                            on:click=move |_| send()
                        >
                            <Icon icon=lucide::SEND_ICON />
                        </Button>
                    </InputGroupAddon>
                </InputGroup>
            </CardFooter>
        </Card>
    }
}
