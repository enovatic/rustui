use leptos::ev::KeyboardEvent;
use leptos::html::{Div, Input};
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
struct ChatGroup {
    /// No author means the group is yours: end-aligned, primary, no avatar.
    author: Option<Author>,
    time: &'static str,
    lines: Vec<String>,
}

const AMARA: Author = Author {
    name: "Amara Okafor",
    initials: "AO",
    avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
};
const LUCAS: Author = Author {
    name: "Lucas Martin",
    initials: "LM",
    avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
};
const PRIYA: Author = Author {
    name: "Priya Shah",
    initials: "PS",
    avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
};
const MIRA: Author = Author {
    name: "Mira Stone",
    initials: "MS",
    avatar: "https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80",
};

const NO_VALUE: Option<String> = None;

const MEMBERS: [Author; 4] = [AMARA, LUCAS, PRIYA, MIRA];

fn thread() -> Vec<ChatGroup> {
    let group = |author, time, lines: &[&str]| ChatGroup {
        author,
        time,
        lines: lines.iter().map(ToString::to_string).collect(),
    };
    vec![
        group(Some(PRIYA), "9:05 AM", &["Morning! Slides are in the shared drive."]),
        group(Some(AMARA), "9:12 AM", &["Launch review moved to 4 PM.", "Can everyone still make it?"]),
        group(Some(LUCAS), "9:14 AM", &["Works for me 👍"]),
        group(None, "9:15 AM", &["I'm in. Demo build is ready."]),
        group(Some(PRIYA), "9:21 AM", &["Same. Big room is booked."]),
    ]
}

#[component]
pub fn CEmojiPicker2() -> impl IntoView {
    let groups = RwSignal::new(thread());
    let text = RwSignal::new(String::new());
    let log = NodeRef::<Div>::new();
    let input = NodeRef::<Input>::new();
    let empty = Memo::new(move |_| text.read().trim().is_empty());

    Effect::new(move |_| {
        groups.track();
        if let Some(log) = log.get() {
            log.set_scroll_top(log.scroll_height());
        }
    });

    // A blurred input keeps its selection, so the emoji replaces it and the caret lands after it.
    let insert = move |picked: EmojiPickerSelection| {
        let Some(field) = input.get_untracked() else { return };
        let value: Vec<u16> = field.value().encode_utf16().collect();
        let start = field.selection_start().ok().flatten().map_or(value.len(), |at| at as usize);
        let end = field.selection_end().ok().flatten().map_or(start, |at| at as usize);
        let emoji: Vec<u16> = picked.value.encode_utf16().collect();
        let next = String::from_utf16_lossy(&[&value[..start], &emoji, &value[end..]].concat());
        let caret = u32::try_from(start + emoji.len()).unwrap_or(u32::MAX);
        field.set_value(&next);
        let _ = field.set_selection_range(caret, caret);
        text.set(next);
    };

    let send = move || {
        if empty.get_untracked() {
            return;
        }
        let line = text.get_untracked().trim().to_string();
        groups.update(|groups| match groups.last_mut().filter(|last| last.author.is_none()) {
            Some(last) => last.lines.push(line),
            None => groups.push(ChatGroup { author: None, time: "Just now", lines: vec![line] }),
        });
        text.set(String::new());
        if let Some(input) = input.get_untracked() {
            let _ = input.focus();
        }
    };

    let message = move |group: ChatGroup| {
        let sender = match group.author {
            Some(author) => view! {
                <span class="text-foreground">{author.name}</span>
                <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full"></span>
            }
            .into_any(),
            // The hidden word keeps the log from announcing a bare time.
            None => view! { <span class="sr-only">"You"</span> }.into_any(),
        };
        let variant = if group.author.is_some() { BubbleVariant::Muted } else { BubbleVariant::Default };
        view! {
            <Message align=if group.author.is_some() { MessageAlign::Start } else { MessageAlign::End }>
                {group
                    .author
                    .map(|author| {
                        view! {
                            <MessageAvatar attr:aria-hidden="true" class="self-start">
                                <Avatar>
                                    <AvatarImage src=author.avatar alt="" />
                                    <AvatarFallback>{author.initials}</AvatarFallback>
                                </Avatar>
                            </MessageAvatar>
                        }
                    })}
                <MessageContent>
                    <MessageHeader>
                        <span class="flex items-center gap-1.5">
                            {sender} <span class="font-normal">{group.time}</span>
                        </span>
                    </MessageHeader>
                    <BubbleGroup class="w-full">
                        {group
                            .lines
                            .into_iter()
                            .map(|line| {
                                view! {
                                    <Bubble variant=variant>
                                        <BubbleContent>{line}</BubbleContent>
                                    </Bubble>
                                }
                            })
                            .collect_view()}
                    </BubbleGroup>
                </MessageContent>
            </Message>
        }
    };

    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"#launch-crew"</CardTitle>
                <CardDescription>"4 members"</CardDescription>
                <CardAction>
                    <AvatarGroup attr:aria-hidden="true">
                        {MEMBERS
                            .map(|member| {
                                view! {
                                    <Avatar size=AvatarSize::Sm>
                                        <AvatarImage src=member.avatar alt="" />
                                        <AvatarFallback>{member.initials}</AvatarFallback>
                                    </Avatar>
                                }
                            })
                            .collect_view()}
                    </AvatarGroup>
                </CardAction>
            </CardHeader>
            <div>
                <Separator />
                // Focusable so Safari keyboard users can scroll back through the history.
                <CardContent
                    {..node_ref::<Div, _>(log)}
                    attr:role="log"
                    attr:aria-label="Messages in #launch-crew"
                    attr:tabindex="0"
                    class="max-h-160 overflow-y-auto"
                >
                    <div class="flex flex-col gap-6 pt-4">
                        {move || groups.get().into_iter().map(message).collect_view()}
                    </div>
                </CardContent>
            </div>
            <CardContent>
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
                        attr:placeholder="Message #launch-crew"
                        attr:aria-label="Message #launch-crew"
                    />
                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                        // Held at no value so the trigger keeps its smiley: this button inserts.
                        <EmojiPicker value=NO_VALUE label="Add emoji" on_emoji_select=insert>
                            <EmojiPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::IconSm />
                            <EmojiPickerContent
                                side=Side::Top
                                align=Align::End
                                return_focus=move |()| input.get_untracked().map(Into::into)
                            />
                        </EmojiPicker>
                        // Never `disabled`: inside an InputGroup that greys out the whole composer.
                        <Button
                            variant=Signal::derive(move || {
                                if empty.get() { ButtonVariant::Ghost } else { ButtonVariant::Default }
                            })
                            size=ButtonSize::IconSm
                            attr:aria-label="Send message"
                            attr:aria-disabled=move || empty.get().to_string()
                            on:click=move |_| send()
                        >
                            <Icon icon=lucide::SEND_ICON />
                        </Button>
                    </InputGroupAddon>
                </InputGroup>
            </CardContent>
        </Card>
    }
}
