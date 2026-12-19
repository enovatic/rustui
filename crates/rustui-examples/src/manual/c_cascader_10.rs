use leptos::prelude::*;
use rustui::*;

fn flag_icon(flag: &'static str) -> ViewFn {
    ViewFn::from(
        move || view! { <span aria-hidden="true" class="w-5 text-center text-base leading-none">{flag}</span> },
    )
}

fn laender() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("europa", "Europa").icon(flag_icon("🌍")).children([
            CascaderNode::new("europa.de", "Deutschland").icon(flag_icon("🇩🇪")),
            CascaderNode::new("europa.fr", "Frankreich").icon(flag_icon("🇫🇷")),
            CascaderNode::new("europa.it", "Italien").icon(flag_icon("🇮🇹")),
            CascaderNode::new("europa.nl", "Niederlande").icon(flag_icon("🇳🇱")),
            CascaderNode::new("europa.at", "Österreich").icon(flag_icon("🇦🇹")),
            CascaderNode::new("europa.pl", "Polen").icon(flag_icon("🇵🇱")),
            CascaderNode::new("europa.pt", "Portugal").icon(flag_icon("🇵🇹")),
            CascaderNode::new("europa.se", "Schweden").icon(flag_icon("🇸🇪")),
            CascaderNode::new("europa.ch", "Schweiz").icon(flag_icon("🇨🇭")),
            CascaderNode::new("europa.es", "Spanien").icon(flag_icon("🇪🇸")),
        ]),
        CascaderNode::new("asien", "Asien").icon(flag_icon("🌏")).children([
            CascaderNode::new("asien.cn", "China").icon(flag_icon("🇨🇳")),
            CascaderNode::new("asien.in", "Indien").icon(flag_icon("🇮🇳")),
            CascaderNode::new("asien.id", "Indonesien").icon(flag_icon("🇮🇩")),
            CascaderNode::new("asien.jp", "Japan").icon(flag_icon("🇯🇵")),
            CascaderNode::new("asien.kr", "Südkorea").icon(flag_icon("🇰🇷")),
            CascaderNode::new("asien.th", "Thailand").icon(flag_icon("🇹🇭")),
            CascaderNode::new("asien.vn", "Vietnam").icon(flag_icon("🇻🇳")),
        ]),
        CascaderNode::new("afrika", "Afrika").icon(flag_icon("🌍")).children([
            CascaderNode::new("afrika.eg", "Ägypten").icon(flag_icon("🇪🇬")),
            CascaderNode::new("afrika.gh", "Ghana").icon(flag_icon("🇬🇭")),
            CascaderNode::new("afrika.ke", "Kenia").icon(flag_icon("🇰🇪")),
            CascaderNode::new("afrika.ma", "Marokko").icon(flag_icon("🇲🇦")),
            CascaderNode::new("afrika.ng", "Nigeria").icon(flag_icon("🇳🇬")),
            CascaderNode::new("afrika.za", "Südafrika").icon(flag_icon("🇿🇦")),
        ]),
        CascaderNode::new("nordamerika", "Nordamerika").icon(flag_icon("🌎")).children([
            CascaderNode::new("nordamerika.ca", "Kanada").icon(flag_icon("🇨🇦")),
            CascaderNode::new("nordamerika.mx", "Mexiko").icon(flag_icon("🇲🇽")),
            CascaderNode::new("nordamerika.us", "Vereinigte Staaten").icon(flag_icon("🇺🇸")),
        ]),
        CascaderNode::new("mittelamerika", "Mittelamerika").icon(flag_icon("🌎")).children([
            CascaderNode::new("mittelamerika.bz", "Belize").icon(flag_icon("🇧🇿")),
            CascaderNode::new("mittelamerika.cr", "Costa Rica").icon(flag_icon("🇨🇷")),
            CascaderNode::new("mittelamerika.gt", "Guatemala").icon(flag_icon("🇬🇹")),
            CascaderNode::new("mittelamerika.pa", "Panama").icon(flag_icon("🇵🇦")),
        ]),
        CascaderNode::new("suedamerika", "Südamerika").icon(flag_icon("🌎")).children([
            CascaderNode::new("suedamerika.ar", "Argentinien").icon(flag_icon("🇦🇷")),
            CascaderNode::new("suedamerika.br", "Brasilien").icon(flag_icon("🇧🇷")),
            CascaderNode::new("suedamerika.cl", "Chile").icon(flag_icon("🇨🇱")),
            CascaderNode::new("suedamerika.co", "Kolumbien").icon(flag_icon("🇨🇴")),
            CascaderNode::new("suedamerika.pe", "Peru").icon(flag_icon("🇵🇪")),
            CascaderNode::new("suedamerika.uy", "Uruguay").icon(flag_icon("🇺🇾")),
        ]),
        CascaderNode::new("ozeanien", "Ozeanien").icon(flag_icon("🌏")).children([
            CascaderNode::new("ozeanien.au", "Australien").icon(flag_icon("🇦🇺")),
            CascaderNode::new("ozeanien.fj", "Fidschi").icon(flag_icon("🇫🇯")),
            CascaderNode::new("ozeanien.nz", "Neuseeland").icon(flag_icon("🇳🇿")),
            CascaderNode::new("ozeanien.pg", "Papua-Neuguinea").icon(flag_icon("🇵🇬")),
        ]),
    ]
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

// Toutes les chaînes du sélecteur en allemand, y compris celles que seul un lecteur d'écran prononce.
fn labels() -> CascaderLabels {
    CascaderLabels {
        search: |parent| match parent {
            Some(parent) => format!("{parent} durchsuchen..."),
            None => "Land suchen...".into(),
        },
        back: "Zurück",
        empty: "Keine Ergebnisse gefunden.",
        loading: "Wird geladen...",
        selected_count: |count| format!("{count} ausgewählt"),
        breadcrumb_label: "Navigationspfad",
        panel_label: "Länderauswahl",
        root_level: "Alle Regionen",
        item_count: |count| plural(count, "Land", "Länder"),
        branch_affordance: "Untermenü",
        keyboard_hint: |mode, _| {
            match mode {
                CascaderMode::Tree => {
                    "Mit der Pfeiltaste nach rechts aufklappen, mit der Pfeiltaste nach links zuklappen."
                }
                CascaderMode::Columns => {
                    "Mit der Pfeiltaste nach rechts die nächste Spalte öffnen, mit der Pfeiltaste nach links zurück."
                }
                CascaderMode::Drill => {
                    "Mit der Pfeiltaste nach rechts eine Ebene öffnen, mit der Pfeiltaste nach links zurück."
                }
            }
            .into()
        },
        root_announcement: |count| format!("Alle Regionen, {}", plural(count, "Region", "Regionen")),
        level_announcement: |parent, depth, count| {
            format!("{parent}, Ebene {depth}, {}", plural(count, "Land", "Länder"))
        },
        results_announcement: |count| if count == 1 { "1 Ergebnis".into() } else { format!("{count} Ergebnisse") },
        ..CascaderLabels::default()
    }
}

#[component]
pub fn CCascader10() -> impl IntoView {
    let value = RwSignal::new(String::new());
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader items=laender() value=value on_value_change=move |next| value.set(next) labels=labels()>
                // Le nom du champ est annoncé dans la langue de sa valeur.
                <CascaderTrigger
                    attr:aria-label="Land"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Land wählen" />
                </CascaderTrigger>
                <CascaderContent class="w-72">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderEmpty />
                        <CascaderList>
                            <CascaderItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
        </div>
    }
}
