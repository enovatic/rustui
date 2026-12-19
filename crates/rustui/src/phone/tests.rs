//! Compare la mise en forme à celle de `libphonenumber-js`, relevée par `tools/parity/phone-reference.mjs`.

use super::{PhoneNumber, parse_phone_number, typing};
use serde_json::{Value, json};

fn known(phone: Option<PhoneNumber>) -> Value {
    phone.map_or(Value::Null, |phone| {
        json!([
            phone.country(),
            phone.e164(),
            phone.format_national(),
            phone.format_international(),
            phone.is_valid(),
            phone.is_possible()
        ])
    })
}

#[test]
fn types_like_the_original() {
    let path = std::env::var("PHONE_REFERENCE").ok();
    let text = match &path {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => include_str!("reference.json").to_string(),
    };
    let cases: Vec<(Option<String>, String, Value, Value, Value, Value, Value)> = serde_json::from_str(&text).unwrap();
    let mut wrong = Vec::new();
    for (country, text, shown, value, found, number, parsed) in &cases {
        let (state, output) = typing(country.as_deref(), text);
        let got = json!([
            output,
            state.value(),
            state.country().map(|plan| plan.country),
            known(state.phone()),
            known(parse_phone_number(text, country.as_deref()))
        ]);
        let expected = json!([shown, value, found, number, parsed]);
        if got != expected {
            wrong.push(format!("{country:?} {text}\n  attendu {expected}\n  obtenu  {got}"));
        }
    }
    let first = wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} cas sur {} différents\n{first}", wrong.len(), cases.len());
}
