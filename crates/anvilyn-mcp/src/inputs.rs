use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    /// Project-relative directory; symbolic links are denied.
    #[serde(default = "dot")]
    pub path: String,
    /// Traversal depth within the configured ceiling.
    #[serde(default = "depth")]
    pub depth: usize,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    #[serde(default = "dot")]
    pub path: String,
    /// A bounded literal text query, never a shell command or regular expression.
    pub query: String,
    #[serde(default = "limit")]
    pub limit: usize,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub name: String,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recent {
    #[serde(default = "limit")]
    pub limit: usize,
}
fn dot() -> String {
    ".".into()
}
fn depth() -> usize {
    3
}
fn limit() -> usize {
    20
}
