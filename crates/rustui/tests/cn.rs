//! Compare `cn` à tous les appels réels enregistrés en rendant les 1 264 exemples React.
use std::path::Path;

#[test]
fn identique_au_paquet_npm_sur_le_corpus() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cn-corpus.json");
    let corpus: Vec<(String, String)> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(corpus.len() > 2000);
    let diffs: Vec<_> = corpus
        .iter()
        .map(|(input, want)| (input, want, rustui::tw_merge(input)))
        .filter(|(_, want, got)| *want != got)
        .collect();
    for (input, want, got) in diffs.iter().take(8) {
        eprintln!("IN   {input}\nWANT {want}\nGOT  {got}\n");
    }
    assert!(diffs.is_empty(), "{} écarts sur {}", diffs.len(), corpus.len());
}
