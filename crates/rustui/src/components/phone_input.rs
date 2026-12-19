//! Champ de téléphone avec choix du pays : d'après `phone-input.tsx` (MIT, ReUI) et `react-phone-number-input` (MIT).

use super::button::button_as;
use super::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxSeparator,
    ComboboxTrigger,
};
use super::field::caret_at_end;
use super::generated::{ButtonSize, ButtonVariant};
use super::scroll_area::ScrollArea;
use super::select::Choices;
use crate::behavior::{ElementSlot, Values, ensure_id};
use crate::cn;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::focus;
use crate::phone::{self, Entry, EntryRules};
use leptos::prelude::*;
use leptos::web_sys::{Event, HtmlInputElement, KeyboardEvent};

/// Hauteur du champ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhoneInputSize {
    #[default]
    Default,
    Sm,
    Lg,
}

/// Champ de téléphone, précédé d'un bouton qui choisit le pays.
///
/// Le numéro est mis en forme pendant la frappe, et le drapeau suit l'indicatif tapé. La valeur est toujours
/// au format E.164, vide tant qu'aucun numéro n'est commencé ; [`is_valid_phone_number`](crate::is_valid_phone_number)
/// dit si elle est complète. Les attributs HTML vont au champ.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::PhoneInput;
/// # fn demo() -> impl IntoView {
/// let phone = RwSignal::new(String::new());
/// view! {
///     <PhoneInput value=phone on_value_change=move |number| phone.set(number) default_country="FR" attr:name="phone" />
/// }
/// # }
/// ```
#[component]
pub fn PhoneInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] variant: PhoneInputSize,
    /// Numéro au format E.164, comme `+33612345678`. Sans `on_value_change`, c'est seulement le numéro de départ.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Reçoit le numéro au format E.164, vide si le champ l'est.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// Pays dont les numéros peuvent être tapés sans indicatif : `FR`, `BE`…
    #[prop(into, optional)]
    default_country: MaybeProp<String>,
    /// Prévenu quand le pays change, choisi dans la liste ou déduit du numéro. Vide pour un pays inconnu.
    #[prop(into, optional)]
    on_country_change: Option<Callback<String>>,
    /// Pays proposés, tous par défaut.
    #[prop(into, optional)]
    countries: Values,
    /// Nom d'un pays à partir de son code, pour traduire la liste. Les noms sont en anglais par défaut.
    #[prop(into, optional)]
    country_name: Option<Callback<String, String>>,
    /// Impose l'écriture internationale (`true`) ou nationale (`false`). Sans cette prop, les deux sont acceptées.
    #[prop(into, optional)]
    international: MaybeProp<bool>,
    /// Ignore les chiffres en trop.
    #[prop(into, optional)]
    limit_max_length: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Empêche d'écrire dans le champ. Le pays reste modifiable, comme dans l'original.
    #[prop(into, optional)]
    read_only: MaybeProp<bool>,
    /// Signale un numéro refusé.
    #[prop(into, optional)]
    invalid: MaybeProp<bool>,
    /// Classes de la liste des pays.
    #[prop(into, optional)]
    popup_class: MaybeProp<String>,
) -> impl IntoView {
    let offered = StoredValue::new(phone::supported(&countries.0));
    let default_country = move || default_country.get().and_then(|country| phone::known(&country));
    let given = move || value.get().filter(|value| !value.is_empty());
    let with_rules = move |default_country: Option<&'static str>, read: &dyn Fn(EntryRules) -> Entry| {
        offered.with_value(|offered| {
            read(EntryRules {
                default_country,
                international: international.get_untracked(),
                countries: offered.as_deref(),
                limit_length: limit_max_length.get_untracked().unwrap_or(false),
            })
        })
    };
    let now = move |read: &dyn Fn(EntryRules) -> Entry| with_rules(untrack(default_country), read);

    let entry = RwSignal::new(now(&|rules| rules.start(untrack(given).as_deref())));
    let country = Memo::new(move |_| entry.with(|entry| entry.country));
    let shown = Memo::new(move |_| entry.with(|entry| phone::format_incomplete(&entry.digits, entry.country)));

    Effect::new(move |before: Option<(Option<String>, Option<&'static str>)>| {
        let (value, default) = (given(), default_country());
        if let Some((value_before, default_before)) = before {
            entry.maybe_update(|entry| {
                let moved = offered.with_value(|offered| {
                    let rules = EntryRules {
                        default_country: default,
                        international: international.get_untracked(),
                        countries: offered.as_deref(),
                        limit_length: false,
                    };
                    rules.follow(entry, value.as_deref(), (value_before.as_deref(), default_before))
                });
                moved.map(|moved| *entry = moved).is_some()
            });
        }
        (value, default)
    });
    Effect::new(move |before: Option<Option<&'static str>>| {
        let (country, before) = (country.get(), before.unwrap_or_else(|| untrack(default_country)));
        if let Some(on_country_change) = on_country_change.filter(|_| country != before) {
            on_country_change.run(country.unwrap_or_default().to_string());
        }
        country
    });

    let change = move |next: Entry| {
        let number = next.value.clone().unwrap_or_default();
        entry.set(next);
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(number);
        }
    };
    let field = ElementSlot::new();
    let input = move || field.input();
    let pick = move |country: String| {
        let Some(country) = phone::known(&country) else { return };
        let next = now(&|rules| entry.with_untracked(|before| rules.picked(before, country)));
        if let Some(input) = input() {
            focus(&input, false);
        }
        change(next);
    };
    let on_input = move |ev: Event| {
        let el: HtmlInputElement = event_target(&ev);
        let text = el.value();
        let next = entry.with_untracked(|before| {
            let mut digits = phone::incomplete(&text);
            // Effacer un signe de ponctuation efface le chiffre qui le précède.
            if digits == before.digits && phone::format_incomplete(&digits, before.country).starts_with(&text) {
                digits.pop();
            }
            now(&|rules| rules.typed(before, digits.clone()))
        });
        let shown = phone::format_incomplete(&next.digits, next.country);
        if text != shown {
            el.set_value(&shown);
        }
        change(next);
    };
    let on_key = move |ev: KeyboardEvent| {
        // En écriture internationale, le `+` ne s'efface pas.
        let on_plus = || input().and_then(|input| input.selection_start().ok().flatten()) == Some(1);
        if ev.key() == "Backspace" && international.get_untracked() == Some(true) && on_plus() {
            ev.prevent_default();
        }
    };

    ensure_id(field);
    caret_at_end(field);
    let focused = RwSignal::new(false);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let read_only = Signal::derive(move || read_only.get().unwrap_or(false));
    let frame = move || {
        let invalid = invalid.get().unwrap_or(false);
        let on = |on: bool, class: &'static str| if on { class } else { "" };
        cn!(
            "flex",
            on(
                invalid,
                "[&_*[data-slot=combobox-trigger]]:border-destructive [&_*[data-slot=combobox-trigger]]:ring-destructive/50"
            ),
            class.get().unwrap_or_default(),
            "PhoneInput",
            on(focused.get(), "PhoneInput--focus"),
            on(disabled.get(), "PhoneInput--disabled"),
            on(read_only.get(), "PhoneInput--readOnly")
        )
    };
    let height = match variant {
        PhoneInputSize::Default => "",
        PhoneInputSize::Sm => "h-7",
        PhoneInputSize::Lg => "h-9",
    };
    let field_class = cn!(
        "cn-input w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
        "ring-none! rounded-s-none outline-none! focus:z-1",
        height,
        "PhoneInputInput"
    );
    let choices = StoredValue::new(choices(offered.get_value(), country_name));
    forward_attrs(field, move |attrs| {
        view! {
            <div class=frame>
                <CountrySelect choices variant country disabled on_pick=Callback::new(pick) popup_class />
                <input
                    type="tel"
                    autocomplete="tel"
                    data-slot="input"
                    disabled=move || disabled.get()
                    data-disabled=move || disabled.get().then_some("")
                    readonly=move || read_only.get()
                    aria-invalid=move || invalid.get().map(|invalid| invalid.to_string())
                    class=field_class
                    prop:value=move || shown.get()
                    value=move || shown.get()
                    on:input=on_input
                    on:keydown=on_key
                    on:focus=move |_| focused.set(true)
                    on:blur=move |_| focused.set(false)
                    {..field.capture()}
                    {..attrs}
                />
            </div>
        }
        .into_any()
    })
}

/// Pays proposés et leur nom, dans l'ordre alphabétique.
fn choices(offered: Option<Vec<&'static str>>, name: Option<Callback<String, String>>) -> Vec<(String, String)> {
    let offered = offered.as_deref();
    let all = phone::countries().iter().filter(|country| offered.is_none_or(|offered| offered.contains(country)));
    let Some(name) = name else {
        return all.map(|country| (country.to_string(), phone::name(country).to_string())).collect();
    };
    let mut named: Vec<_> = all.map(|country| (country.to_string(), name.run(country.to_string()))).collect();
    // Le serveur n'affiche pas la liste : seul le navigateur a besoin de l'ordre de la langue.
    #[cfg(target_arch = "wasm32")]
    named.sort_by(|(_, a), (_, b)| {
        let (a, b) = (leptos::web_sys::js_sys::JsString::from(a.as_str()), b.as_str());
        a.locale_compare(b, &leptos::web_sys::js_sys::Array::new(), &leptos::web_sys::js_sys::Object::new()).cmp(&0)
    });
    #[cfg(not(target_arch = "wasm32"))]
    named.sort_by(|(_, a), (_, b)| a.cmp(b));
    named
}

#[component]
fn CountrySelect(
    choices: StoredValue<Vec<(String, String)>>,
    variant: PhoneInputSize,
    country: Memo<Option<&'static str>>,
    disabled: Signal<bool>,
    on_pick: Callback<String>,
    popup_class: MaybeProp<String>,
) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let found = Memo::new(move |_| {
        let query = search.get().to_lowercase();
        let matches = |(_, label): &&(String, String)| label.to_lowercase().contains(&query);
        Choices(choices.with_value(|all| all.iter().filter(matches).cloned().collect()))
    });
    let any = Memo::new(move |_| found.with(|found| !found.0.is_empty()));
    let size = match variant {
        PhoneInputSize::Default => ButtonSize::Default,
        PhoneInputSize::Sm => ButtonSize::Sm,
        PhoneInputSize::Lg => ButtonSize::Lg,
    };
    let button = button_as(ButtonVariant::Outline, size).with_class(Signal::derive(move || {
        cn!(
            "style-vega:rounded-s-md style-nova:rounded-s-lg style-maia:rounded-s-4xl style-lyra:rounded-s-none style-mira:rounded-s-md style-luma:rounded-s-3xl style-rhea:rounded-s-2xl style-sera:rounded-s-none rounded-e-none flex gap-1 border-e-0 px-2.5 py-0 leading-none hover:bg-transparent focus:z-10 data-pressed:bg-transparent",
            if disabled.get() { "opacity-50" } else { "" }
        )
    }));
    // Un pays inconnu se voit au globe : le bouton n'annonce pas un choix manquant.
    let button = button.attrs([("data-placeholder", Signal::stored(None))]);
    let code = Signal::derive(move || country.get().unwrap_or_default().to_string());
    let row = move |(code, label): (String, String)| {
        let (title, calling_code) = (label.clone(), format!("+{}", phone::calling_code(&code)));
        view! {
            <ComboboxItem value=code.clone() class="flex items-center gap-2">
                <Flag country=code.clone() title=title.clone() />
                <span class="flex-1 text-sm">{label.clone()}</span>
                <span class="text-foreground/50 text-sm">{calling_code.clone()}</span>
            </ComboboxItem>
        }
    };
    let rows = move || found.get().0;
    // Un pays écarté par la recherche n'a plus que son code.
    let named = move || Some(found.read().name(&code.read())).filter(|name| !name.is_empty());
    let list = move || {
        view! {
            <div class="relative flex max-h-[inherit]">
                <div class="style-vega:p-1 style-nova:p-1 style-maia:p-1 style-lyra:p-0 style-mira:p-1 style-luma:p-1.5 style-sera:p-1.5 style-rhea:p-1 flex max-h-[inherit] w-full scroll-pt-2 scroll-pb-2 flex-col overscroll-contain">
                    <ScrollArea class="size-full min-h-0 **:data-[slot=scroll-area-scrollbar]:m-0 [&_[data-slot=scroll-area-viewport]]:h-full [&_[data-slot=scroll-area-viewport]]:overscroll-contain">
                        <For each=rows key=|(code, _)| code.clone() children=row />
                    </ScrollArea>
                </div>
            </div>
        }
    };
    view! {
        // Comme l'original, la liste s'ouvre en haut, quel que soit le pays.
        <Combobox items=found value=code on_value_change=on_pick follow_choice=false>
            <ComboboxTrigger disabled render=button class="cn-combobox-trigger" icon=|| ()>
                <span class="sr-only">
                    {named}
                </span>
                {move || {
                    let code = code.get();
                    view! { <Flag title=code.clone() country=code /> }
                }}
            </ComboboxTrigger>
            <ComboboxContent class=Signal::derive(move || {
                cn!("w-xs *:data-[slot=input-group]:bg-transparent", popup_class.get().unwrap_or_default())
            })>
                <ComboboxInput
                    value=search
                    on:input=move |ev| search.set(event_target_value(&ev))
                    show_trigger=false
                    class="border-input focus-visible:border-border rounded-none border-0 px-0 py-2.5 shadow-none ring-0! outline-none! focus-visible:ring-0 focus-visible:ring-offset-0"
                    attr:placeholder="e.g. United States"
                />
                <ComboboxSeparator />
                <ComboboxEmpty class="px-4 py-2.5 text-sm">"No country found."</ComboboxEmpty>
                <ComboboxList class="p-0">{move || any.get().then(list)}</ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}

/// Drapeau d'un pays, ou un globe quand le pays est inconnu.
#[component]
fn Flag(country: String, title: String) -> impl IntoView {
    let flag = match phone::flag(&country) {
        Some((frame, drawing)) => {
            let title = title.replace('&', "&amp;").replace('<', "&lt;");
            let drawing = format!("<title>{title}</title>{drawing}");
            view! { <svg xmlns="http://www.w3.org/2000/svg" viewBox=frame inner_html=drawing></svg> }.into_any()
        }
        None => view! { <Icon icon=lucide::GLOBE_ICON class="size-4 opacity-60" /> }.into_any(),
    };
    view! {
        <span class="flex h-4 w-4 items-center justify-center [&_svg:not([class*='size-'])]:size-full! [&_svg:not([class*='size-'])]:rounded-[5px]">
            {flag}
        </span>
    }
}
