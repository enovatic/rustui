//! Bouton, panneau, recherche, teinte, onglets et aperçu.

use super::layout::{PADDING, TabIcon, VISIBLE_ROWS};
use super::{Ctx, Emoji, EmojiPickerDataStatus, EmojiPickerList, Section, ctx};
use crate::behavior::flag;
use crate::components::button::{InputGroupAddon, InputGroupButton};
use crate::components::disclosure::{Tabs, TabsList, TabsTrigger};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::field::InputGroupInput;
use crate::components::generated::{
    ButtonSize, ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, TabsListVariant, button_variants,
};
use crate::components::picker::{InPopup, cycle_tab};
use crate::components::popover::{PopoverContent, PopoverTrigger};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Frame, Slot, active_element, body, num};
use crate::overlay::menu::Menu;
use crate::overlay::popup::ClickOwner;
use crate::overlay::{Align, Side};
use crate::{As, cn};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{HtmlElement, KeyboardEvent};

// ------------------------------------------------------------------ dessin

/// Polices d'emojis du système. `--emoji-picker-font` les remplace par une police en couleurs hébergée par l'application.
const EMOJI_FONT_CLASS: &str = "font-[family-name:var(--emoji-picker-font,Apple_Color_Emoji,Twemoji_Mozilla,Segoe_UI_Emoji,Segoe_UI_Symbol,Noto_Color_Emoji,sans-serif)] leading-none";

pub(super) fn glyph(ctx: Ctx, emoji: Option<Emoji>, value: String, class: &str) -> AnyView {
    match emoji {
        Some(emoji) if ctx.render_emoji.is_some() => ctx.render_emoji.map(|draw| draw.run((emoji, value))).into_any(),
        Some(emoji) if emoji.src.is_some() => view! {
            <img
                src=emoji.src.clone()
                alt=""
                width="64"
                height="64"
                loading="lazy"
                decoding="async"
                draggable="false"
                class=cn!("size-[1em] object-contain", class)
            />
        }
        .into_any(),
        _ => view! { <span class=cn!(EMOJI_FONT_CLASS, class)>{value}</span> }.into_any(),
    }
}

/// Une valeur dessinée comme dans la grille, images personnalisées comprises. Pour un bouton ou un affichage.
#[component]
pub fn EmojiPickerValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeur à montrer. Par défaut, celle du sélecteur. Un texte vide montre `placeholder`.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Ce qui remplace une valeur vide.
    #[prop(into, optional)]
    placeholder: ViewFn,
) -> impl IntoView {
    let ctx = ctx();
    let shown = Memo::new(move |_| {
        let value = value.get().or_else(|| ctx.values.with(|values| values.first().cloned()));
        value.filter(|value| !value.is_empty())
    });
    view! {
        <span
            data-slot="emoji-picker-value"
            data-placeholder=move || flag(shown.read().is_none())
            class=move || cn!("inline-flex items-center justify-center", class.get().unwrap_or_default())
        >
            {move || match shown.get() {
                Some(value) => glyph(ctx, ctx.find(&value), value, ""),
                None => placeholder.run(),
            }}
        </span>
    }
}

// ------------------------------------------------------------------ bouton

/// Bouton qui ouvre le sélecteur : la valeur, ou un visage souriant.
///
/// Le survoler ou l'atteindre au clavier demande déjà les données, pour que la grille soit prête à l'ouverture.
#[component]
pub fn EmojiPickerTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Icon.into())] size: Signal<ButtonSize>,
    /// Nom du bouton. Par défaut, celui du sélecteur suivi de l'emoji choisi.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let value = Memo::new(move |_| {
        let first = ctx.values.with(|values| values.first().cloned());
        first.filter(|_| !ctx.multiple)
    });
    let computed = move || {
        if ctx.labelled_by.read().is_some() {
            return None;
        }
        let labels = ctx.labels();
        let name = ctx.label.get().unwrap_or_else(|| labels.trigger.to_string());
        let Some(value) = value.get() else { return Some(name) };
        // Avant les données, l'emoji tient lieu de nom : les lecteurs d'écran savent le lire.
        let chosen = ctx.find(&value).map_or(value, |emoji| (labels.format_label)(&emoji.label));
        Some(format!("{name}: {chosen}"))
    };
    let invalid = move |value: &'static str| Signal::derive(move || ctx.invalid.get().then(|| value.to_string()));
    let bare = children.is_none();
    let larger = move || if bare && value.read().is_some() { "text-lg" } else { "" }.to_string();
    let render = As::button()
        .slot("emoji-picker-trigger")
        .base(Signal::derive(move || button_variants(Some(variant.get()), Some(size.get())).to_string()))
        .class(Signal::derive(larger))
        .attrs([
            ("id", ctx.id),
            ("aria-label", Signal::derive(move || label.get().or_else(computed))),
            ("aria-labelledby", Signal::derive(move || ctx.labelled_by.get())),
            ("aria-describedby", Signal::derive(move || ctx.described_by.get())),
            ("aria-invalid", invalid("true")),
            ("data-invalid", invalid("")),
            ("data-placeholder", Signal::derive(move || value.read().is_none().then(String::new))),
        ])
        .on(ev::pointerenter, move |_| ctx.wanted.set(true))
        .on(ev::focus, move |_| ctx.wanted.set(true))
        .with(ctx.trigger.capture());
    view! {
        <PopoverTrigger class=class disabled=ctx.disabled render=render>
            {match children {
                Some(children) => children(),
                None => {
                    (move || match value.read().is_some() {
                        true => view! { <EmojiPickerValue /> }.into_any(),
                        false => view! { <Icon icon=lucide::SMILE_PLUS_ICON /> }.into_any(),
                    })
                        .into_any()
                }
            }}
        </PopoverTrigger>
    }
}

// ------------------------------------------------------------------ panneau

pub(super) fn is_touch_screen() -> bool {
    window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|query| query.matches())
}

/// Panneau flottant : celui par défaut, ou ses enfants, entourés d'un [`EmojiPickerPanel`]. Tab tourne à l'intérieur.
#[component]
pub fn EmojiPickerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Identifiant du titre. Par défaut, le libellé du sélecteur.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
    /// Où va le focus à la fermeture : le champ où l'emoji s'insère, par exemple. Par défaut, le bouton.
    #[prop(into, optional)]
    return_focus: Option<Callback<(), Option<HtmlElement>>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = ctx();
    let name = move || {
        let alone = ctx.labelled_by.read().is_none();
        alone.then(|| ctx.label.get().unwrap_or_else(|| ctx.labels().panel.to_string()))
    };
    // La recherche, sauf sur un écran tactile : le clavier qu'elle ferait monter cacherait la grille.
    let initial_focus = Callback::new(move |_: HtmlElement| {
        ctx.search.peek().filter(|_| !is_touch_screen()).or_else(|| ctx.list.peek())
    });
    let final_focus = Callback::new(move |()| return_focus.and_then(|to| to.run(())));
    // Jamais plus haut que la place libre : la grille cède des lignes la première.
    let class = Signal::derive(move || {
        cn!(
            "max-h-[min(var(--available-height,100dvh),var(--radix-popover-content-available-height,100dvh))] w-auto gap-0 overflow-hidden p-0",
            class.get().unwrap_or_default()
        )
    });
    let children = StoredValue::new(children);
    let panel = move || match children.get_value() {
        Some(children) => view! { <EmojiPickerPanel>{children()}</EmojiPickerPanel> }.into_any(),
        None => view! { <EmojiPickerPanel /> }.into_any(),
    };
    // Dans un groupe de saisie, un clic d'ici ne doit pas ramener le focus au champ du groupe.
    view! {
        <Provider value=ClickOwner(None)>
            <PopoverContent
                side=side
                side_offset=side_offset
                align=align
                align_offset=align_offset
                initial_focus=initial_focus
                final_focus=final_focus
                class=class
                attr:aria-labelledby=move || labelled_by.get().or_else(|| ctx.labelled_by.get())
                attr:aria-label=name
                on:keydown=move |ev: KeyboardEvent| cycle_tab(&ev)
            >
                <Provider value=InPopup>{panel()}</Provider>
            </PopoverContent>
        </Provider>
    }
}

/// Déclarations de style, où celles de l'appelant remplacent celles du composant.
fn merged_style(mut own: Vec<(String, String)>, given: Option<&str>) -> String {
    for (name, value) in given.unwrap_or_default().split(';').filter_map(|rule| rule.split_once(':')) {
        let (name, value) = (name.trim(), value.trim().to_string());
        match own.iter_mut().find(|(known, _)| known == name) {
            Some((_, known)) => *known = value,
            None => own.push((name.to_string(), value)),
        }
    }
    own.into_iter().map(|(name, value)| format!("{name}:{value}")).collect::<Vec<_>>().join(";")
}

/// La surface du sélecteur. Posée directement dans un [`EmojiPicker`](super::EmojiPicker), sans bouton, elle reste ouverte.
///
/// Sans enfants, elle montre la recherche, les onglets, la grille, puis l'aperçu et la teinte.
#[component]
pub fn EmojiPickerPanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Style de la surface, par exemple pour changer `--emoji-picker-padding`.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let inline = use_context::<InPopup>().is_none();
    Effect::new(move |_| ctx.wanted.set(true));
    let name = move || {
        let alone = inline && ctx.labelled_by.read().is_none();
        alone.then(|| ctx.label.get().unwrap_or_else(|| ctx.labels().panel.to_string()))
    };
    let measures = move || {
        let size = ctx.size.get();
        let px = |value: f64| format!("{}px", num(value));
        let rows = f64::from(u32::try_from(VISIBLE_ROWS).unwrap_or_default());
        [
            ("cell", px(size.cell)),
            ("emoji", px(size.emoji)),
            ("header", px(size.header)),
            ("gutter", px(size.gutter)),
            ("padding", px(PADDING)),
            ("columns", ctx.columns.get().to_string()),
            ("list-height", px(size.header + rows * size.cell + size.gutter)),
        ]
        .map(|(name, value)| (format!("--emoji-picker-{name}"), value))
        .to_vec()
    };
    // Les titres fixes peignent la surface qui les porte : une carte sur place, sinon le panneau flottant.
    let surface = if inline {
        "[--emoji-picker-surface:var(--color-card)]"
    } else {
        "[--emoji-picker-surface:var(--color-popover)]"
    };
    view! {
        <div
            role=inline.then_some("group")
            aria-labelledby=move || ctx.labelled_by.get().filter(|_| inline)
            aria-label=name
            data-slot="emoji-picker-panel"
            data-columns=move || ctx.auto_columns.get().then_some("auto")
            data-disabled=move || flag(ctx.disabled.get())
            style=move || merged_style(measures(), style.get().as_deref())
            class=move || {
                cn!(
                    "flex min-h-0 w-[calc(var(--emoji-picker-columns)*var(--emoji-picker-cell)+var(--emoji-picker-gutter)*2)] max-w-full min-w-0 flex-col data-disabled:pointer-events-none data-disabled:opacity-50 data-[columns=auto]:w-full",
                    surface,
                    class.get().unwrap_or_default()
                )
            }
        >
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        <EmojiPickerHeader>
                            <EmojiPickerSearch />
                        </EmojiPickerHeader>
                        <EmojiPickerCategories />
                        <EmojiPickerList />
                        <EmojiPickerFooter>
                            <EmojiPickerPreview />
                            <EmojiPickerSkinTone />
                        </EmojiPickerFooter>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// La ligne au-dessus de la grille, pour la recherche et ce qui l'accompagne.
#[component]
pub fn EmojiPickerHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="emoji-picker-header"
            class=move || {
                cn!(
                    "flex items-center gap-2 px-(--emoji-picker-padding) pt-(--emoji-picker-padding) pb-2",
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

/// La ligne sous la grille : l'aperçu et la teinte par défaut.
#[component]
pub fn EmojiPickerFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="emoji-picker-footer"
            class=move || {
                cn!(
                    "flex h-10 shrink-0 items-center gap-2 border-t px-(--emoji-picker-padding)",
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

// ------------------------------------------------------------------ recherche

/// Champ de recherche. Le focus y reste pendant que les flèches parcourent la grille ; Entrée choisit l'emoji désigné.
///
/// Les attributs `attr:` et `on:` vont au champ.
#[component]
pub fn EmojiPickerSearch(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    let own = Slot::new();
    let target = crate::behavior::ElementSlot::new();
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() {
            return;
        }
        // Dans un panneau flottant, Échap ferme ; sur place, il vide la recherche.
        let clears = ev.key() == "Escape" && !ctx.query.read_untracked().is_empty() && !ctx.open.get_untracked();
        if clears {
            ev.prevent_default();
            ctx.set_query(String::new());
        } else {
            ctx.navigate(&ev, true);
        }
    };
    let clear = move |_| {
        ctx.set_query(String::new());
        if let Some(search) = own.peek() {
            let _ = search.focus();
        }
    };
    forward_attrs(target, move |attrs| {
        let input = view! {
            <InputGroupInput
                r#type="text"
                attr:role="combobox"
                attr:aria-expanded="true"
                attr:aria-controls=move || ctx.list_id.get()
                attr:aria-activedescendant=move || ctx.position.get().and_then(|at| ctx.option_id(at))
                attr:aria-autocomplete="list"
                attr:aria-label=move || ctx.labels().search
                attr:placeholder=move || placeholder.get().unwrap_or_else(|| ctx.labels().search.to_string())
                attr:autocomplete="off"
                {..custom_attribute("autocorrect", "off")}
                attr:autocapitalize="off"
                attr:spellcheck="false"
                attr:enterkeyhint="search"
                disabled=ctx.disabled
                attr:value=move || ctx.query.get()
                prop:value=move || ctx.query.get()
                on:input=move |ev| ctx.set_query(event_target_value(&ev))
                on:focus=move |_| ctx.focused.set(true)
                on:blur=move |_| ctx.focused.set(false)
                on:keydown=on_key
            />
        }
        .add_any_attr(attrs)
        .add_any_attr(own.capture())
        .add_any_attr(ctx.search.capture())
        .add_any_attr(target.capture());
        let has_query = Memo::new(move |_| !ctx.query.read().is_empty());
        view! {
            <InputGroup
                data_slot="emoji-picker-search"
                class=Signal::derive(move || cn!("flex-1", class.get().unwrap_or_default()))
            >
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON />
                </InputGroupAddon>
                {input}
                {move || {
                    has_query
                        .get()
                        .then(|| {
                            view! {
                                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                    <InputGroupButton
                                        size=InputGroupButtonSize::IconXs
                                        attr:aria-label=move || ctx.labels().clear_search
                                        data_slot="emoji-picker-search-clear"
                                        on:click=clear
                                    >
                                        <Icon icon=lucide::XICON />
                                    </InputGroupButton>
                                </InputGroupAddon>
                            }
                        })
                }}
            </InputGroup>
        }
        .into_any()
    })
}

// ------------------------------------------------------------------ teinte

const TONE_HANDS: [&str; 6] = ["✋", "✋🏻", "✋🏼", "✋🏽", "✋🏾", "✋🏿"];

fn tone_glyph(tone: impl Fn() -> u8 + Send + Sync + 'static) -> impl IntoView {
    view! {
        <span aria-hidden="true" class=cn!(EMOJI_FONT_CLASS, "text-base")>
            {move || TONE_HANDS[usize::from(tone())]}
        </span>
    }
}

/// Après un choix à la souris, le menu laisse le focus à la page : dans un panneau, le clavier serait perdu.
fn rescue_focus(menu: Menu, trigger: Slot) {
    let frame = Frame::new();
    Effect::new(move |before: Option<bool>| {
        let shown = menu.popup.mounted.get();
        if before == Some(true) && !shown {
            frame.request(move || {
                if active_element().is_none_or(|el| el == body())
                    && let Some(trigger) = trigger.peek()
                {
                    let _ = trigger.focus();
                }
            });
        }
        shown
    });
}

/// Bouton qui montre une main dans la teinte courante et ouvre les six teintes.
///
/// Le choix vaut pour tous les emojis qui en ont. À côté de la recherche, `Outline` et `Icon` lui donnent sa hauteur.
#[component]
pub fn EmojiPickerSkinTone(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
) -> impl IntoView {
    let ctx = ctx();
    let trigger = Slot::new();
    let name = move || {
        let labels = ctx.labels();
        format!("{}: {}", labels.skin_tone, labels.skin_tones[usize::from(ctx.skin_tone.get())])
    };
    let render = As::button()
        .slot("emoji-picker-skin-tone")
        .base(Signal::derive(move || button_variants(Some(variant.get()), Some(size.get())).to_string()))
        .attr("aria-label", Signal::derive(name))
        .with(trigger.capture());
    let rescue = move || rescue_focus(expect_context::<Menu>(), trigger);
    view! {
        <DropdownMenu>
            {rescue()}
            <DropdownMenuTrigger class=class disabled=ctx.disabled render=render>
                {tone_glyph(move || ctx.skin_tone.get())}
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-40">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>{move || ctx.labels().skin_tone}</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        value=Signal::derive(move || Some(ctx.skin_tone.get().to_string()))
                        on_value_change=move |tone: String| {
                            if let Ok(tone) = tone.parse() {
                                ctx.set_skin_tone.run(tone);
                            }
                        }
                    >
                        {(0..6_u8)
                            .map(|tone| {
                                view! {
                                    <DropdownMenuRadioItem value=tone.to_string() close_on_click=true>
                                        {tone_glyph(move || tone)}
                                        {move || ctx.labels().skin_tones[usize::from(tone)]}
                                    </DropdownMenuRadioItem>
                                }
                            })
                            .collect_view()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

// ------------------------------------------------------------------ onglets

/// Onglets de catégories : ils amènent la grille à leur section et suivent son défilement.
///
/// Les flèches passent de l'un à l'autre ; Entrée ou Espace y va. Pendant une recherche, un onglet l'efface.
#[component]
pub fn EmojiPickerCategories(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = ctx();
    let waiting = Memo::new(move |_| ctx.loading.status.get() != EmojiPickerDataStatus::Ready);
    let tabs = move || if waiting.get() { ctx.placeholder_tabs.get() } else { ctx.tabs.get() };
    // Le défilement choisit l'onglet : un clic déplace la grille, qui déplace l'onglet.
    let current = move || {
        if ctx.searching.get() {
            return String::new();
        }
        let first = || tabs().first().map(|tab| tab.id.clone()).unwrap_or_default();
        ctx.active_section.get().unwrap_or_else(first)
    };
    let ids = move || tabs().iter().map(|tab| tab.id.clone()).collect::<Vec<_>>();
    let tab = move |id: String| {
        let found = {
            let id = id.clone();
            move || tabs().iter().find(|tab| tab.id == id).map(|tab: &Section| tab.label.clone())
        };
        let label = Memo::new(move |_| found());
        let icon = tabs().iter().find(|tab| tab.id == id).map(|tab| match &tab.icon {
            TabIcon::Known(icon) => view! { <Icon icon=*icon /> }.into_any(),
            TabIcon::Custom(icon) => icon.run(),
        });
        let (category, target) = (id.clone(), id.clone());
        view! {
            <TabsTrigger
                value=id
                attr:aria-label=move || label.get()
                controls=Signal::derive(move || ctx.list_id.get())
                attr:title=move || label.get()
                disabled=Signal::derive(move || waiting.get() || ctx.disabled.get())
                data_slot="emoji-picker-category"
                attr:data-category=category
                class="max-w-9 min-w-0 px-0"
                on:click=move |_| ctx.jump_to(target.clone())
            >
                {icon}
            </TabsTrigger>
        }
    };
    view! {
        <div
            data-slot="emoji-picker-categories"
            class=move || {
                cn!(
                    "shrink-0 border-b px-(--emoji-picker-padding) first:pt-(--emoji-picker-padding) last:pb-(--emoji-picker-padding) [[data-slot=emoji-picker-list]~&]:border-t [[data-slot=emoji-picker-list]~&]:border-b-0 [[data-slot=emoji-picker-list]~&]:pt-1",
                    class.get().unwrap_or_default()
                )
            }
        >
            <Tabs value=Signal::derive(move || Some(current()))>
                <TabsList
                    variant=TabsListVariant::Line
                    attr:aria-label=move || ctx.labels().categories
                    class="w-full justify-between"
                >
                    <For
                        each=ids
                        key=Clone::clone
                        children=tab
                    />
                </TabsList>
            </Tabs>
        </div>
    }
}

// ------------------------------------------------------------------ aperçu

/// L'emoji désigné, en grand, avec son nom et son premier code ; la valeur tant que rien n'est désigné.
///
/// Pour les yeux seulement : la grille l'annonce déjà.
#[component]
pub fn EmojiPickerPreview(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = ctx();
    let chosen = move || {
        let value = ctx.values.with(|values| values.first().cloned()).filter(|_| !ctx.multiple)?;
        Some((ctx.find(&value)?, value))
    };
    let shown = Memo::new(move |_| {
        let active = ctx.active_emoji().map(|emoji| {
            let value = ctx.toned(&emoji);
            (emoji, value)
        });
        active.or_else(chosen)
    });
    let content = move || {
        let Some((emoji, value)) = shown.get() else {
            return view! {
                <span class="text-muted-foreground flex size-[22px] shrink-0 items-center justify-center [&_svg]:size-5">
                    <Icon icon=lucide::SMILE_PLUS_ICON />
                </span>
                <span class="text-muted-foreground truncate text-sm">{ctx.labels().preview}</span>
            }
            .into_any();
        };
        let name = (ctx.labels().format_label)(&emoji.label);
        // Deux points, code, deux points : trois textes, comme l'original.
        let code = emoji.shortcodes.first().map(|code| {
            view! {
                <span class="text-muted-foreground text-xs leading-5">":" {code.clone()} ":"</span>
            }
        });
        view! {
            {glyph(ctx, Some(emoji.clone()), value, "shrink-0 text-[22px]")}
            <span class="flex h-5 min-w-0 flex-1 flex-wrap items-baseline gap-x-2 overflow-hidden">
                <span class="max-w-full truncate text-sm leading-5 font-medium">{name}</span>
                {code}
            </span>
        }
        .into_any()
    };
    view! {
        <div
            aria-hidden="true"
            data-slot="emoji-picker-preview"
            class=move || cn!("flex min-w-0 flex-1 items-center gap-2 select-none", class.get().unwrap_or_default())
        >
            {content}
        </div>
    }
}
