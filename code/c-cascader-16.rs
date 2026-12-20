use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

const REGIONS: &[(&str, &str, usize, &[(&str, &str, &str)])] = &[
    (
        "europe",
        "Europe",
        612,
        &[
            ("DE", "Germany", "Berlin,Munich,Hamburg,Cologne"),
            ("FR", "France", "Paris,Lyon,Marseille,Toulouse"),
            ("GB", "United Kingdom", "London,Manchester,Birmingham,Glasgow"),
            ("IT", "Italy", "Rome,Milan,Naples,Turin"),
            ("ES", "Spain", "Madrid,Barcelona,Valencia,Seville"),
            ("PL", "Poland", "Warsaw,Krakow,Gdansk,Wroclaw"),
            ("NL", "Netherlands", "Amsterdam,Rotterdam,Utrecht,Eindhoven"),
            ("BE", "Belgium", "Brussels,Antwerp,Ghent,Liege"),
            ("SE", "Sweden", "Stockholm,Gothenburg,Malmo,Uppsala"),
            ("PT", "Portugal", "Lisbon,Porto,Braga,Coimbra"),
        ],
    ),
    (
        "americas",
        "Americas",
        528,
        &[
            ("US", "United States", "New York,Chicago,Los Angeles,Miami"),
            ("BR", "Brazil", "Sao Paulo,Rio de Janeiro,Belo Horizonte,Recife"),
            ("MX", "Mexico", "Mexico City,Guadalajara,Monterrey,Puebla"),
            ("CO", "Colombia", "Bogota,Medellin,Cali,Barranquilla"),
            ("AR", "Argentina", "Buenos Aires,Cordoba,Rosario,Mendoza"),
            ("CA", "Canada", "Toronto,Montreal,Vancouver,Calgary"),
            ("PE", "Peru", "Lima,Arequipa,Trujillo,Cusco"),
            ("VE", "Venezuela", "Caracas,Maracaibo,Valencia,Barquisimeto"),
            ("CL", "Chile", "Santiago,Valparaiso,Concepcion,Antofagasta"),
            ("EC", "Ecuador", "Quito,Guayaquil,Cuenca,Ambato"),
        ],
    ),
    (
        "apac",
        "Asia Pacific",
        674,
        &[
            ("IN", "India", "Mumbai,Delhi,Bengaluru,Chennai"),
            ("CN", "China", "Shanghai,Beijing,Shenzhen,Chengdu"),
            ("ID", "Indonesia", "Jakarta,Surabaya,Bandung,Medan"),
            ("PK", "Pakistan", "Karachi,Lahore,Islamabad,Faisalabad"),
            ("JP", "Japan", "Tokyo,Osaka,Nagoya,Fukuoka"),
            ("PH", "Philippines", "Manila,Cebu,Davao,Quezon City"),
            ("VN", "Vietnam", "Hanoi,Ho Chi Minh City,Da Nang,Can Tho"),
            ("TH", "Thailand", "Bangkok,Chiang Mai,Phuket,Khon Kaen"),
            ("KR", "South Korea", "Seoul,Busan,Incheon,Daegu"),
            ("MY", "Malaysia", "Kuala Lumpur,Penang,Johor Bahru,Ipoh"),
        ],
    ),
    (
        "africa",
        "Africa",
        431,
        &[
            ("NG", "Nigeria", "Lagos,Abuja,Kano,Port Harcourt"),
            ("ET", "Ethiopia", "Addis Ababa,Dire Dawa,Mekelle,Hawassa"),
            ("EG", "Egypt", "Cairo,Alexandria,Giza,Luxor"),
            ("CD", "DR Congo", "Kinshasa,Lubumbashi,Goma,Kisangani"),
            ("TZ", "Tanzania", "Dar es Salaam,Dodoma,Mwanza,Arusha"),
            ("ZA", "South Africa", "Johannesburg,Cape Town,Durban,Pretoria"),
            ("KE", "Kenya", "Nairobi,Mombasa,Kisumu,Nakuru"),
            ("SD", "Sudan", "Khartoum,Omdurman,Port Sudan,Nyala"),
            ("MA", "Morocco", "Casablanca,Rabat,Marrakesh,Tangier"),
            ("GH", "Ghana", "Accra,Kumasi,Tamale,Takoradi"),
        ],
    ),
    (
        "mideast",
        "Middle East",
        386,
        &[
            ("TR", "Turkiye", "Istanbul,Ankara,Izmir,Bursa"),
            ("IR", "Iran", "Tehran,Mashhad,Isfahan,Shiraz"),
            ("IQ", "Iraq", "Baghdad,Basra,Mosul,Erbil"),
            ("SA", "Saudi Arabia", "Riyadh,Jeddah,Dammam,Mecca"),
            ("YE", "Yemen", "Sanaa,Aden,Taiz,Hodeidah"),
            ("SY", "Syria", "Damascus,Aleppo,Homs,Latakia"),
            ("JO", "Jordan", "Amman,Zarqa,Irbid,Aqaba"),
            ("IL", "Israel", "Tel Aviv,Jerusalem,Haifa,Beersheba"),
            ("AE", "United Arab Emirates", "Dubai,Abu Dhabi,Sharjah,Al Ain"),
            ("OM", "Oman", "Muscat,Salalah,Sohar,Nizwa"),
        ],
    ),
    (
        "oceania",
        "Oceania",
        317,
        &[
            ("AU", "Australia", "Sydney,Melbourne,Brisbane,Perth"),
            ("NZ", "New Zealand", "Auckland,Wellington,Christchurch,Hamilton"),
            ("PG", "Papua New Guinea", "Port Moresby,Lae,Mount Hagen,Madang"),
            ("FJ", "Fiji", "Suva,Nadi,Lautoka,Labasa"),
            ("SB", "Solomon Islands", "Honiara,Auki,Gizo,Munda"),
            ("NC", "New Caledonia", "Noumea,Mont-Dore,Dumbea,Paita"),
            ("PF", "French Polynesia", "Papeete,Faaa,Punaauia,Pirae"),
            ("VU", "Vanuatu", "Port Vila,Luganville,Isangel,Lakatoro"),
            ("WS", "Samoa", "Apia,Vaitele,Faleasiu,Salelologa"),
            ("TO", "Tonga", "Nuku'alofa,Neiafu,Haveluloto,Vaini"),
        ],
    ),
];

/// Découpage d'un pays en marchés, dans l'ordre où un annuaire commercial les ajoute.
const MARKET_ZONES: [&str; 18] = [
    "",
    "Metro",
    "North",
    "South",
    "East",
    "West",
    "Central",
    "Northeast",
    "Northwest",
    "Southeast",
    "Southwest",
    "Ring",
    "Corridor",
    "Inner Ring",
    "Outer Ring",
    "North Ring",
    "South Ring",
    "Outskirts",
];

struct Market {
    /// Territoire dans le pays, jamais le nom d'une région.
    area: String,
    /// Abonnés joignables, en milliers.
    subscribers: u32,
}

/// La teinte dit ce que vaut le chiffre ; `pin` la garde quand la ligne est en surbrillance.
const REACH_TIERS: [(u32, BadgeVariant, &str); 4] = [
    (750, BadgeVariant::SuccessLight, "text-success-foreground! dark:text-success!"),
    (500, BadgeVariant::InfoLight, "text-info-foreground! dark:text-info!"),
    (250, BadgeVariant::PrimaryLight, "text-primary! dark:text-primary!"),
    (0, BadgeVariant::WarningLight, "text-warning-foreground! dark:text-warning!"),
];

fn reach_tier(subscribers: u32) -> (BadgeVariant, &'static str) {
    let tier = REACH_TIERS.iter().find(|tier| subscribers >= tier.0).unwrap_or(&REACH_TIERS[3]);
    (tier.1, tier.2)
}

/// Mélange déterministe sur 32 bits : une ligne qui sort de la fenêtre et y revient garde son chiffre.
fn mix(n: u32) -> u32 {
    let mut h = n ^ 0x9e37_79b9;
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// Drapeau tiré du code ISO : chaque lettre devient son indicateur régional.
fn flag_of(iso2: &str) -> String {
    iso2.chars().filter_map(|letter| char::from_u32(letter as u32 + 127_397)).collect()
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn total_markets() -> usize {
    REGIONS.iter().map(|region| region.2).sum()
}

fn build_directory() -> Vec<CascaderNode> {
    REGIONS
        .iter()
        .enumerate()
        .map(|(r, &(region_id, region_label, markets, countries))| {
            let cities: Vec<Vec<&str>> = countries.iter().map(|country| country.2.split(',').collect()).collect();
            let children = (0..markets).map(|i| {
                // Les pays alternent : un écran de lignes montre dix drapeaux plutôt qu'un seul répété.
                let c = i % countries.len();
                let (iso2, country, _) = countries[c];
                let list = &cities[c];
                let k = i / countries.len();
                let zone = MARKET_ZONES[(k / list.len()) % MARKET_ZONES.len()];
                let city = list[k % list.len()];
                let area = if zone.is_empty() { city.to_string() } else { format!("{city} {zone}") };
                let seed = r as u32 * 7919 + i as u32 * 31 + iso2.as_bytes()[0] as u32;
                let flag = flag_of(iso2);
                CascaderNode::new(format!("{region_id}.{}.{k}", iso2.to_lowercase()), country)
                    .icon(ViewFn::from(move || {
                        view! { <span aria-hidden="true" class="text-base leading-none">{flag.clone()}</span> }
                    }))
                    // « Munich » ou « DE » trouvent la ligne sans être son libellé.
                    .keywords([area.clone(), iso2.to_string()])
                    .data(Market { area, subscribers: 40 + mix(seed) % 960 })
            });
            CascaderNode::new(region_id, region_label)
                .icon(ViewFn::from(|| view! { <Icon icon=lucide::GLOBE_ICON class="size-4" /> }))
                .children(children.collect::<Vec<_>>())
        })
        .collect()
}

#[component]
pub fn CCascader16() -> impl IntoView {
    let items = RwSignal::new(Vec::<CascaderNode>::new());
    let loaded = RwSignal::new(false);
    let value = RwSignal::new(String::new());
    // Construit hors du premier rendu : près de 3 000 éléments ne doivent pas retarder l'affichage.
    Effect::new(move |_| {
        request_animation_frame(move || {
            items.try_set(build_directory());
            loaded.try_set(true);
        });
    });
    let total = thousands(total_markets());
    let sizes: Vec<usize> = REGIONS.iter().map(|region| region.2).collect();
    let smallest = thousands(sizes.iter().copied().min().unwrap_or(0));
    let largest = thousands(sizes.iter().copied().max().unwrap_or(0));
    let country_count: usize = REGIONS.iter().map(|region| region.3.len()).sum();
    let render_label: CascaderItemView = Arc::new(|node, state| {
        if state.branch {
            return Some(
                view! { <span class="w-full truncate text-start font-medium">{node.label.clone()}</span> }.into_any(),
            );
        }
        let market = node.data_as::<Market>();
        let subscribers = market.map_or(0, |market| market.subscribers);
        let area = market.map(|market| market.area.clone());
        let (variant, pin) = reach_tier(subscribers);
        Some(
            view! {
                <span class="flex w-full min-w-0 items-center gap-2">
                    <span class="min-w-0 flex-1 truncate text-start">{node.label.clone()}</span>
                    <span class="text-muted-foreground min-w-0 truncate text-xs">{area}</span>
                    <Badge variant=variant class=format!("shrink-0 tabular-nums {pin}")>
                        {subscribers}
                        "k"
                        // Un « 612k » seul, lu après un nom de pays, ne veut rien dire.
                        <span class="sr-only">" subscribers"</span>
                    </Badge>
                </span>
            }
            .into_any(),
        )
    });
    // Le pays d'abord, puis le territoire : le chemin complet répéterait la région.
    let selected_view: CascaderValueView = Arc::new(|selected, _path| {
        let Some(node) = selected.into_iter().next() else {
            return view! { <span class="text-muted-foreground truncate">"Select a market"</span> }.into_any();
        };
        let area = node.data_as::<Market>().map(|market| market.area.clone());
        view! {
            {node.icon.as_ref().map(|icon| icon.run())}
            <span class="min-w-0 truncate">{node.label.clone()}</span>
            <span class="text-muted-foreground min-w-0 truncate text-xs">{area}</span>
        }
        .into_any()
    });
    let loading = total.clone();
    view! {
        <div class="flex w-full flex-col items-center gap-2 p-4">
            <Cascader
                items=items
                value=value
                on_value_change=move |next| value.set(next)
                disabled=Signal::derive(move || !loaded.get())
                estimate_row_size=36.0
                render_label=render_label
            >
                <CascaderTrigger
                    attr:aria-label="Market"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-80 justify-between gap-2 font-normal")
                >
                    {move || {
                        if loaded.get() {
                            view! { <CascaderValue class="gap-2" view=selected_view.clone() /> }.into_any()
                        } else {
                            view! {
                                <span class="text-muted-foreground flex items-center gap-2">
                                    <Spinner class="size-4" />
                                    "Loading "
                                    {loading.clone()}
                                    " markets..."
                                </span>
                            }
                            .into_any()
                        }
                    }}
                </CascaderTrigger>
                <CascaderContent class="w-80">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderEmpty />
                        // La fenêtre a besoin d'une zone défilante de hauteur connue.
                        <CascaderList max_height="288px">
                            <CascaderVirtualItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
            <p class="text-muted-foreground text-xs">
                {total.clone()} " markets in " {country_count} " countries," " " {smallest} " to " {largest} " "
                "per region across " {REGIONS.len()} " regions."
            </p>
        </div>
    }
}
