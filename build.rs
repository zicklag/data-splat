fn main() {
    #[cfg(feature = "embed-templates")]
    minijinja_embed::embed_templates!("templates");
}
