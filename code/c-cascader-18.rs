use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::collections::HashSet;

fn globe_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GLOBE_ICON class="size-4" /> })
}

fn compass_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::COMPASS_ICON class="size-4" /> })
}

/// Drapeau d'un code pays : deux indicateurs régionaux Unicode.
fn flag_of(iso2: &str) -> String {
    iso2.chars().filter_map(|letter| char::from_u32(letter as u32 + 127397)).collect()
}

fn flag_icon(iso2: &'static str) -> ViewFn {
    ViewFn::from(move || {
        view! { <span aria-hidden="true" class="w-5 text-center text-base leading-none">{flag_of(iso2)}</span> }
    })
}

type Region = (&'static str, &'static str, &'static [(&'static str, &'static str)]);
type Continent = (&'static str, &'static str, &'static [Region]);

const CONTINENTS: &[Continent] = &[
    (
        "europe",
        "Europe",
        &[
            (
                "western",
                "Western Europe",
                &[
                    ("DE", "Germany"),
                    ("FR", "France"),
                    ("NL", "Netherlands"),
                    ("BE", "Belgium"),
                    ("AT", "Austria"),
                    ("CH", "Switzerland"),
                ],
            ),
            (
                "northern",
                "Northern Europe",
                &[
                    ("GB", "United Kingdom"),
                    ("IE", "Ireland"),
                    ("SE", "Sweden"),
                    ("NO", "Norway"),
                    ("DK", "Denmark"),
                    ("FI", "Finland"),
                ],
            ),
            ("southern", "Southern Europe", &[("IT", "Italy"), ("ES", "Spain"), ("PT", "Portugal"), ("GR", "Greece")]),
            ("central", "Central Europe", &[("PL", "Poland"), ("CZ", "Czechia"), ("HU", "Hungary"), ("RO", "Romania")]),
        ],
    ),
    (
        "americas",
        "Americas",
        &[
            ("north", "North America", &[("US", "United States"), ("CA", "Canada"), ("MX", "Mexico")]),
            (
                "south",
                "South America",
                &[("BR", "Brazil"), ("AR", "Argentina"), ("CL", "Chile"), ("CO", "Colombia"), ("PE", "Peru")],
            ),
            (
                "central",
                "Central America",
                &[("CR", "Costa Rica"), ("PA", "Panama"), ("GT", "Guatemala"), ("DO", "Dominican Republic")],
            ),
        ],
    ),
    (
        "apac",
        "Asia Pacific",
        &[
            (
                "east",
                "East Asia",
                &[("JP", "Japan"), ("KR", "South Korea"), ("CN", "China"), ("TW", "Taiwan"), ("HK", "Hong Kong")],
            ),
            (
                "southeast",
                "Southeast Asia",
                &[
                    ("SG", "Singapore"),
                    ("MY", "Malaysia"),
                    ("TH", "Thailand"),
                    ("VN", "Vietnam"),
                    ("ID", "Indonesia"),
                    ("PH", "Philippines"),
                ],
            ),
            ("south", "South Asia", &[("IN", "India"), ("PK", "Pakistan"), ("BD", "Bangladesh"), ("LK", "Sri Lanka")]),
        ],
    ),
    (
        "mideast",
        "Middle East",
        &[
            (
                "gulf",
                "Gulf States",
                &[
                    ("AE", "United Arab Emirates"),
                    ("SA", "Saudi Arabia"),
                    ("QA", "Qatar"),
                    ("KW", "Kuwait"),
                    ("BH", "Bahrain"),
                    ("OM", "Oman"),
                ],
            ),
            ("levant", "Levant", &[("IL", "Israel"), ("JO", "Jordan"), ("LB", "Lebanon")]),
        ],
    ),
    (
        "africa",
        "Africa",
        &[
            ("north", "North Africa", &[("MA", "Morocco"), ("EG", "Egypt"), ("TN", "Tunisia"), ("DZ", "Algeria")]),
            ("west", "West Africa", &[("NG", "Nigeria"), ("GH", "Ghana"), ("SN", "Senegal"), ("CI", "Cote d'Ivoire")]),
            ("east", "East Africa", &[("KE", "Kenya"), ("TZ", "Tanzania"), ("ET", "Ethiopia"), ("UG", "Uganda")]),
            ("south", "Southern Africa", &[("ZA", "South Africa"), ("BW", "Botswana"), ("NA", "Namibia")]),
        ],
    ),
    (
        "oceania",
        "Oceania",
        &[
            ("anz", "Australia and New Zealand", &[("AU", "Australia"), ("NZ", "New Zealand")]),
            (
                "pacific",
                "Pacific Islands",
                &[("FJ", "Fiji"), ("PG", "Papua New Guinea"), ("NC", "New Caledonia"), ("PF", "French Polynesia")],
            ),
        ],
    ),
];

// Trois segments séparés par des points, jamais un point dans un segment : le résumé compte les séparateurs.
fn zones() -> Vec<CascaderNode> {
    CONTINENTS
        .iter()
        .map(|&(continent, continent_label, regions)| {
            CascaderNode::new(continent, continent_label).icon(globe_icon()).children(regions.iter().map(
                |&(region, region_label, countries)| {
                    CascaderNode::new(format!("{continent}.{region}"), region_label).icon(compass_icon()).children(
                        countries.iter().map(|&(iso2, name)| {
                            CascaderNode::new(format!("{continent}.{region}.{}", iso2.to_lowercase()), name)
                                .icon(flag_icon(iso2))
                                // La recherche trouve l'Allemagne sur « DE » comme sur son nom.
                                .keywords([iso2])
                        }),
                    )
                },
            ))
        })
        .collect()
}

#[component]
fn ZoneValue() -> impl IntoView {
    let selection = use_cascader_selection();
    move || {
        let committed: HashSet<String> = selection.selected().into_iter().map(|node| node.value).collect();
        // Une valeur que l'arbre ne connaît plus donne un chemin vide : on l'écarte avant de lire sa fin.
        let chains: Vec<Vec<CascaderNode>> = selection.paths().into_iter().filter(|path| !path.is_empty()).collect();
        if selection.is_empty() || chains.is_empty() {
            return view! { <span class="text-muted-foreground truncate">"Select shipping destinations"</span> }
                .into_any();
        }
        let countries = chains.iter().filter(|path| path.last().is_some_and(|node| node.children.is_empty())).count();
        let covering = chains
            .iter()
            .filter(|path| path.len() < 2 || !committed.contains(&path[path.len() - 2].value))
            .filter_map(|path| path.last().map(|node| node.label.clone()))
            .collect::<Vec<_>>()
            .join(", ");
        let unit = if countries == 1 { "country" } else { "countries" };
        view! {
            <span class="flex min-w-0 flex-1 items-center gap-1.5 text-start">
                <span class="min-w-0 truncate">{covering}</span>
                <span class="text-muted-foreground shrink-0">{format!("· {countries} {unit}")}</span>
            </span>
        }
        .into_any()
    }
}

#[component]
pub fn CCascader18() -> impl IntoView {
    let value = RwSignal::new(Vec::<String>::new());
    let expanded = RwSignal::new(vec!["europe".to_string(), "europe.western".to_string()]);
    view! {
        <div class="flex w-full justify-center p-4">
            <div class="w-full max-w-sm">
                <Cascader
                    multiple=true
                    cascade=true
                    selectable=CascaderSelectable::Any
                    mode=CascaderMode::Tree
                    items=zones()
                    values=value
                    on_values_change=move |next| value.set(next)
                    expanded=expanded
                    on_expanded_change=move |next| expanded.set(next)
                >
                    <CascaderTrigger
                        attr:aria-label="Shipping destinations"
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                            .with_class("w-full justify-between gap-2 font-normal")
                    >
                        <ZoneValue />
                    </CascaderTrigger>
                    // Plus large que le bouton : chaque niveau de retrait reste pris sur la place du libellé.
                    <CascaderContent class="w-[26rem]">
                        <CascaderPanel>
                            <CascaderNav>
                                <CascaderInput show_back=false />
                            </CascaderNav>
                            <CascaderEmpty />
                            <CascaderList>
                                <CascaderItems />
                            </CascaderList>
                            <CascaderStatus />
                        </CascaderPanel>
                    </CascaderContent>
                </Cascader>
            </div>
        </div>
    }
}
