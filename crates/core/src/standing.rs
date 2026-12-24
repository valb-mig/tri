#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub base: Option<String>,
    pub root: String,
    pub behind: usize,
    pub ahead: usize,
    pub alone: usize,
    pub loose: usize,
    pub landed: bool,
    pub touched: u64,
}
