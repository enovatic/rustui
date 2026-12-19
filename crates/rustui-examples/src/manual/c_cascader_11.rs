use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

// Une tuile de 32 px : la seule taille qui tient dans une ligne à deux lignes de texte.
fn tile(glyph: rustui::icons::IconData) -> ViewFn {
    ViewFn::from(move || {
        view! {
            <IconTile variant=IconTileVariant::Outline size=IconTileSize::Sm>
                <Icon icon=glyph class="size-4" />
            </IconTile>
        }
    })
}

fn globe_icon() -> ViewFn {
    tile(lucide::GLOBE_ICON)
}

fn pin_icon() -> ViewFn {
    tile(lucide::MAP_PIN_ICON)
}

fn locations() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("us", "United States").icon(globe_icon()).description("12 data centers").children([
            CascaderNode::new("us.ca", "California").icon(pin_icon()).description("3 regions").children([
                CascaderNode::new("us.ca.sfo", "San Francisco").icon(pin_icon()).description("us-west-1"),
                CascaderNode::new("us.ca.lax", "Los Angeles").icon(pin_icon()).description("us-west-2"),
            ]),
            CascaderNode::new("us.va", "Virginia")
                .icon(pin_icon())
                .description("2 regions")
                .children([CascaderNode::new("us.va.iad", "Ashburn").icon(pin_icon()).description("us-east-1")]),
            CascaderNode::new("us.or", "Oregon")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("us.or.pdx", "Portland").icon(pin_icon()).description("us-west-3")]),
        ]),
        CascaderNode::new("eu", "European Union").icon(globe_icon()).description("8 data centers").children([
            CascaderNode::new("eu.de", "Germany")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("eu.de.fra", "Frankfurt").icon(pin_icon()).description("eu-central-1")]),
            CascaderNode::new("eu.ie", "Ireland")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("eu.ie.dub", "Dublin").icon(pin_icon()).description("eu-west-1")]),
        ]),
        CascaderNode::new("uk", "United Kingdom").icon(globe_icon()).description("3 data centers").children([
            CascaderNode::new("uk.eng", "England").icon(pin_icon()).description("2 regions").children([
                CascaderNode::new("uk.eng.lhr", "London").icon(pin_icon()).description("eu-west-2"),
                CascaderNode::new("uk.eng.man", "Manchester").icon(pin_icon()).description("eu-west-4"),
            ]),
        ]),
        CascaderNode::new("ca", "Canada").icon(globe_icon()).description("2 data centers").children([
            CascaderNode::new("ca.on", "Ontario")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("ca.on.yyz", "Toronto").icon(pin_icon()).description("ca-central-1")]),
        ]),
        CascaderNode::new("au", "Australia").icon(globe_icon()).description("2 data centers").children([
            CascaderNode::new("au.nsw", "New South Wales")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("au.nsw.syd", "Sydney").icon(pin_icon()).description("ap-southeast-2")]),
        ]),
        CascaderNode::new("jp", "Japan").icon(globe_icon()).description("4 data centers").children([
            CascaderNode::new("jp.kanto", "Kanto")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("jp.kanto.nrt", "Tokyo").icon(pin_icon()).description("ap-northeast-1")]),
        ]),
        CascaderNode::new("br", "Brazil").icon(globe_icon()).description("1 data center").children([
            CascaderNode::new("br.sp", "São Paulo state")
                .icon(pin_icon())
                .description("1 region")
                .children([CascaderNode::new("br.sp.gru", "São Paulo").icon(pin_icon()).description("sa-east-1")]),
        ]),
        CascaderNode::new("cn", "China").icon(globe_icon()).description("Requires a separate account").disabled(true),
    ]
}

#[component]
pub fn CCascader11() -> impl IntoView {
    let value = RwSignal::new(String::new());
    // Seul le bloc du libellé change : la tuile, le chevron et la coche restent ceux de la ligne.
    let render_label: CascaderItemView = Arc::new(|node, _| {
        Some(
            view! {
                <span class="w-full truncate text-start leading-tight">{node.label.clone()}</span>
                {node.description.clone().map(|description| view! {
                    <span class="text-muted-foreground w-full truncate text-start text-xs leading-tight">{description}</span>
                })}
            }
            .into_any(),
        )
    });
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader items=locations() value=value on_value_change=move |next| value.set(next) render_label=render_label>
                <CascaderTrigger
                    attr:aria-label="Region"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Select a region" />
                </CascaderTrigger>
                <CascaderContent class="w-80">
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
