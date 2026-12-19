//! Choix et dépôt de fichiers : sélection, contrôles et aperçus, sans apparence imposée.

use crate::number::to_fixed;
use crate::overlay::dom::{Slot, contains, current_of, node_of, num, target_of};
use leptos::attr::Attribute;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DragEvent, Event, File, FileList, HtmlInputElement, Url};
use send_wrapper::SendWrapper;

/// Fichier déjà enregistré, connu par sa description et son adresse.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileMetadata {
    pub id: String,
    pub name: String,
    /// Taille en octets.
    pub size: f64,
    /// Type MIME, par exemple `image/png`.
    pub mime: String,
    pub url: String,
}

/// Fichier choisi par la personne, ou déjà enregistré.
#[derive(Clone, Debug)]
pub enum UploadSource {
    Picked(SendWrapper<File>),
    Stored(FileMetadata),
}

impl PartialEq for UploadSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Picked(a), Self::Picked(b)) => **a == **b,
            (Self::Stored(a), Self::Stored(b)) => a == b,
            _ => false,
        }
    }
}

impl UploadSource {
    pub fn name(&self) -> String {
        match self {
            Self::Picked(file) => file.name(),
            Self::Stored(file) => file.name.clone(),
        }
    }

    /// Taille en octets.
    pub fn size(&self) -> f64 {
        match self {
            Self::Picked(file) => file.size(),
            Self::Stored(file) => file.size,
        }
    }

    /// Type MIME, vide si le navigateur ne le connaît pas.
    pub fn mime(&self) -> String {
        match self {
            Self::Picked(file) => file.type_(),
            Self::Stored(file) => file.mime.clone(),
        }
    }

    pub fn is_image(&self) -> bool {
        self.mime().starts_with("image/")
    }

    /// Le fichier du navigateur, à envoyer au serveur. Rien pour un fichier déjà enregistré.
    pub fn picked(&self) -> Option<File> {
        match self {
            Self::Picked(file) => Some((**file).clone()),
            Self::Stored(_) => None,
        }
    }
}

impl From<File> for UploadSource {
    fn from(file: File) -> Self {
        Self::Picked(SendWrapper::new(file))
    }
}

/// Fichier de la sélection.
#[derive(Clone, Debug, PartialEq)]
pub struct FileWithPreview {
    pub id: String,
    pub file: UploadSource,
    /// Adresse à donner à une image pour la montrer. Elle cesse d'être valable quand le fichier est retiré.
    pub preview: Option<String>,
}

impl FileWithPreview {
    /// Libère la mémoire de l'aperçu.
    fn release(&self) {
        if let (Some(preview), UploadSource::Picked(_), true) = (&self.preview, &self.file, self.file.is_image()) {
            let _ = Url::revoke_object_url(preview);
        }
    }
}

impl From<FileMetadata> for FileWithPreview {
    fn from(file: FileMetadata) -> Self {
        Self { id: file.id.clone(), preview: Some(file.url.clone()), file: UploadSource::Stored(file) }
    }
}

/// Réglages de [`use_file_upload`].
#[derive(Clone)]
pub struct FileUploadOptions {
    /// Nombre de fichiers à ne pas dépasser. Ne compte que si `multiple` est vrai.
    pub max_files: Option<usize>,
    /// Taille d'un fichier à ne pas dépasser, en octets.
    pub max_size: Option<f64>,
    /// Types acceptés, séparés par des virgules : `.pdf`, `image/*` ou `image/png`. `*` les accepte tous.
    pub accept: String,
    /// Permet plusieurs fichiers. Sinon, un nouveau fichier remplace le précédent.
    pub multiple: bool,
    /// Fichiers déjà enregistrés, présents au départ.
    pub initial_files: Vec<FileMetadata>,
    /// Appelé avec toute la sélection quand elle change.
    pub on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    /// Appelé avec les seuls fichiers qui viennent d'être acceptés.
    pub on_files_added: Option<Callback<Vec<FileWithPreview>>>,
    /// Appelé quand aucun fichier n'a été accepté.
    pub on_error: Option<Callback<Vec<String>>>,
}

impl Default for FileUploadOptions {
    fn default() -> Self {
        Self {
            max_files: None,
            max_size: None,
            accept: "*".to_string(),
            multiple: false,
            initial_files: Vec::new(),
            on_files_change: None,
            on_files_added: None,
            on_error: None,
        }
    }
}

impl FileUploadOptions {
    /// Vrai si `accept` admet un fichier de ce nom et de ce type.
    fn accepts(&self, name: &str, mime: &str) -> bool {
        if self.accept == "*" {
            return true;
        }
        let extension = format!(".{}", name.rsplit('.').next().unwrap_or_default()).to_lowercase();
        self.accept.split(',').map(str::trim).any(|rule| {
            if rule.starts_with('.') {
                return extension == rule.to_lowercase();
            }
            if rule.ends_with("/*") {
                let family = rule.split('/').next().unwrap_or_default();
                return mime.strip_prefix(family).is_some_and(|rest| rest.starts_with('/'));
            }
            mime == rule
        })
    }

    /// Ce qui empêche d'accepter un fichier.
    fn refusal(&self, name: &str, size: f64, mime: &str) -> Option<String> {
        if let Some(max) = self.max_size.filter(|max| size > *max) {
            let subject = if self.multiple { "Some files exceed" } else { "File exceeds" };
            return Some(format!("{subject} the maximum size of {}.", format_bytes(max)));
        }
        (!self.accepts(name, mime)).then(|| format!("File \"{name}\" is not an accepted file type."))
    }
}

/// Sélection de fichiers rendue par [`use_file_upload`].
#[derive(Clone, Copy)]
pub struct FileUpload {
    files: RwSignal<Vec<FileWithPreview>>,
    dragging: RwSignal<bool>,
    errors: RwSignal<Vec<String>>,
    options: RwSignal<FileUploadOptions>,
    input: Slot,
}

/// Prépare une sélection de fichiers.
///
/// [`FileUpload::input_props`] branche le champ de fichier, [`FileUpload::drop_props`] la zone de dépôt :
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::{FileUploadOptions, use_file_upload};
/// # fn demo() -> impl IntoView {
/// let upload = use_file_upload(FileUploadOptions {
///     accept: "image/*".to_string(),
///     max_size: Some(2.0 * 1024.0 * 1024.0),
///     ..Default::default()
/// });
/// view! {
///     <div {..upload.drop_props()}>
///         <input class="sr-only" {..upload.input_props()} />
///         <button on:click=move |_| upload.open_file_dialog()>"Choose"</button>
///     </div>
/// }
/// # }
/// ```
pub fn use_file_upload(options: FileUploadOptions) -> FileUpload {
    let files = options.initial_files.iter().cloned().map(Into::into).collect();
    FileUpload {
        files: RwSignal::new(files),
        dragging: RwSignal::new(false),
        errors: RwSignal::new(Vec::new()),
        options: RwSignal::new(options),
        input: Slot::new(),
    }
}

impl FileUpload {
    /// Fichiers de la sélection.
    pub fn files(self) -> Vec<FileWithPreview> {
        self.files.get()
    }

    /// Vrai tant que des fichiers sont tenus au-dessus de la zone de dépôt.
    pub fn is_dragging(self) -> bool {
        self.dragging.get()
    }

    /// Ce qui a été refusé au dernier ajout.
    pub fn errors(self) -> Vec<String> {
        self.errors.get()
    }

    /// Change les réglages en cours de route.
    pub fn set_options(self, change: impl FnOnce(&mut FileUploadOptions)) {
        self.options.update(change);
    }

    /// Ajoute des fichiers. Ceux que les réglages refusent sont décrits par [`FileUpload::errors`].
    ///
    /// En sélection multiple, rien n'est ajouté si l'un d'eux porte le nom et la taille d'un fichier déjà présent.
    pub fn add_files(self, added: Vec<File>) {
        if added.is_empty() {
            return;
        }
        let options = self.options.get_untracked();
        self.errors.set(Vec::new());
        let fail = |errors: Vec<String>| {
            if let Some(on_error) = options.on_error {
                on_error.run(errors.clone());
            }
            self.errors.set(errors);
        };
        if let Some(max) = options.max_files.filter(|_| options.multiple) {
            if self.files.with_untracked(Vec::len) + added.len() > max {
                return fail(vec![format!("You can only upload a maximum of {max} files.")]);
            }
        }
        let known = |file: &File| {
            self.files.with_untracked(|files| {
                files.iter().any(|known| known.file.name() == file.name() && known.file.size() == file.size())
            })
        };
        if options.multiple && added.iter().any(known) {
            return;
        }
        let mut errors = Vec::new();
        let mut valid = Vec::new();
        for file in added {
            match options.refusal(&file.name(), file.size(), &file.type_()) {
                Some(error) => errors.push(error),
                None => valid.push(FileWithPreview {
                    id: unique_id(&file),
                    preview: Url::create_object_url_with_blob(&file).ok(),
                    file: file.into(),
                }),
            }
        }
        if valid.is_empty() {
            if !options.multiple {
                self.replace(Vec::new());
            }
            fail(errors);
        } else {
            if let Some(on_files_added) = options.on_files_added {
                on_files_added.run(valid.clone());
            }
            if options.multiple {
                let all = self.files.get_untracked().into_iter().chain(valid).collect();
                self.change(all);
            } else {
                self.replace(Vec::new());
                self.change(valid);
            }
            self.errors.set(errors);
        }
        self.reset_input();
    }

    /// Retire un fichier et libère son aperçu.
    pub fn remove_file(self, id: &str) {
        let (gone, kept) = self.files.get_untracked().into_iter().partition::<Vec<_>, _>(|file| file.id == id);
        gone.iter().for_each(FileWithPreview::release);
        self.errors.set(Vec::new());
        self.change(kept);
    }

    /// Vide la sélection et efface les erreurs.
    pub fn clear_files(self) {
        self.errors.set(Vec::new());
        self.replace(Vec::new());
        self.reset_input();
    }

    /// Efface les erreurs.
    pub fn clear_errors(self) {
        self.errors.set(Vec::new());
    }

    /// Ouvre le choix de fichiers du navigateur. À appeler depuis un geste, comme un clic.
    pub fn open_file_dialog(self) {
        if let Some(input) = self.input.peek() {
            input.click();
        }
    }

    pub fn handle_drag_enter(self, ev: &DragEvent) {
        keep(ev);
        self.dragging.set(true);
    }

    pub fn handle_drag_leave(self, ev: &DragEvent) {
        keep(ev);
        // Passer d'un élément à l'autre dans la zone n'en fait pas sortir.
        if !contains(current_of(ev).as_ref(), node_of(ev.related_target()).as_ref()) {
            self.dragging.set(false);
        }
    }

    pub fn handle_drag_over(self, ev: &DragEvent) {
        keep(ev);
    }

    pub fn handle_drop(self, ev: &DragEvent) {
        keep(ev);
        self.dragging.set(false);
        if self.field().is_some_and(|input| input.disabled()) {
            return;
        }
        let mut dropped = listed(ev.data_transfer().and_then(|data| data.files()));
        if !self.options.with_untracked(|options| options.multiple) {
            dropped.truncate(1);
        }
        self.add_files(dropped);
    }

    pub fn handle_file_change(self, ev: &Event) {
        let input = target_of(ev).and_then(|el| el.dyn_into::<HtmlInputElement>().ok());
        self.add_files(listed(input.and_then(|input| input.files())));
    }

    /// Attributs et réactions du `<input>`, à placer avec `{..upload.input_props()}`.
    ///
    /// Un attribut écrit après eux, comme `multiple=false`, l'emporte.
    pub fn input_props(self) -> impl Attribute {
        let attrs = view! {
            <{..}
                type="file"
                accept=move || self.options.with(|options| options.accept.clone())
                multiple=move || self.options.with(|options| options.multiple)
                on:change=move |ev: Event| self.handle_file_change(&ev)
            />
        };
        (attrs, self.input.capture())
    }

    /// Réactions de la zone de dépôt, à placer avec `{..upload.drop_props()}`.
    pub fn drop_props(self) -> impl Attribute {
        view! {
            <{..}
                on:dragenter=move |ev: DragEvent| self.handle_drag_enter(&ev)
                on:dragleave=move |ev: DragEvent| self.handle_drag_leave(&ev)
                on:dragover=move |ev: DragEvent| self.handle_drag_over(&ev)
                on:drop=move |ev: DragEvent| self.handle_drop(&ev)
            />
        }
    }

    fn field(self) -> Option<HtmlInputElement> {
        self.input.peek()?.dyn_into().ok()
    }

    /// Permet de choisir à nouveau le même fichier.
    fn reset_input(self) {
        if let Some(input) = self.field() {
            input.set_value("");
        }
    }

    fn change(self, files: Vec<FileWithPreview>) {
        self.files.set(files.clone());
        if let Some(on_files_change) = self.options.with_untracked(|options| options.on_files_change) {
            on_files_change.run(files);
        }
    }

    /// Comme `change`, en libérant les aperçus des fichiers retirés.
    fn replace(self, files: Vec<FileWithPreview>) {
        self.files.with_untracked(|old| old.iter().for_each(FileWithPreview::release));
        self.change(files);
    }
}

/// Empêche le navigateur d'ouvrir le fichier, et une zone plus large de réagir aussi.
fn keep(ev: &DragEvent) {
    ev.prevent_default();
    ev.stop_propagation();
}

fn listed(files: Option<FileList>) -> Vec<File> {
    files.map(|files| (0..files.length()).filter_map(|at| files.item(at)).collect()).unwrap_or_default()
}

fn unique_id(file: &File) -> String {
    let digits = js_sys::Number::from(js_sys::Math::random()).to_string_with_radix(36).map(String::from);
    let digits = digits.unwrap_or_default();
    format!("{}-{}-{}", file.name(), num(js_sys::Date::now()), digits.get(2..digits.len().min(9)).unwrap_or_default())
}

/// Écrit une taille en octets : `format_bytes(1536.0)` donne `1.5KB`.
pub fn format_bytes(bytes: f64) -> String {
    format_bytes_with(bytes, 2)
}

/// Comme [`format_bytes`], avec au plus `decimals` chiffres après la virgule.
pub fn format_bytes_with(bytes: f64, decimals: usize) -> String {
    const UNITS: [&str; 9] = ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];
    if bytes <= 0.0 || !bytes.is_finite() {
        return "0 Bytes".to_string();
    }
    let mut unit = 0;
    let mut size = bytes;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    let short = to_fixed(size, decimals);
    let short = if short.contains('.') { short.trim_end_matches('0').trim_end_matches('.') } else { &short };
    format!("{short}{}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(accept: &str, multiple: bool) -> FileUploadOptions {
        FileUploadOptions { accept: accept.to_string(), multiple, max_size: Some(2_097_152.0), ..Default::default() }
    }

    #[test]
    fn sizes_read_like_the_original() {
        let cases: &[(f64, usize, &str, &str)] = &include!("file_upload_reference.in");
        for &(bytes, decimals, plain, custom) in cases {
            assert_eq!(format_bytes(bytes), plain, "{bytes}");
            assert_eq!(format_bytes_with(bytes, decimals), custom, "{bytes}, {decimals}");
        }
    }

    #[test]
    fn accept_rules() {
        let accepts = |accept: &str, name: &str, mime: &str| rules(accept, true).accepts(name, mime);
        assert!(accepts("*", "notes", ""));
        assert!(accepts("image/*", "a.png", "image/png"));
        assert!(!accepts("image/*", "a.png", "imagery/png"));
        assert!(!accepts("image/*", "a.png", ""));
        assert!(accepts(".PDF, .docx", "Report.pdf", ""));
        assert!(accepts(".pdf,image/png", "photo", "image/png"));
        assert!(!accepts(".gz", "archive.gz.zip", ""));
        assert!(accepts(".readme", "README", ""));
        assert!(!accepts("*/*", "a.png", "image/png"));
    }

    #[test]
    fn refusals_name_the_first_problem() {
        let many = rules("image/*", true);
        let one = rules("image/*", false);
        assert_eq!(many.refusal("a.png", 2_097_152.0, "image/png"), None);
        let heavy = "Some files exceed the maximum size of 2MB.";
        assert_eq!(many.refusal("a.txt", 2_097_153.0, "text/plain").as_deref(), Some(heavy));
        assert_eq!(one.refusal("a.png", 3e6, "image/png").as_deref(), Some("File exceeds the maximum size of 2MB."));
        assert_eq!(
            one.refusal("a.txt", 1.0, "text/plain").as_deref(),
            Some("File \"a.txt\" is not an accepted file type.")
        );
    }
}
