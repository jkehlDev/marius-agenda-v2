use agenda_core::AgendaConfig;
use std::path::Path;

pub struct RenderContext<'a> {
    pub root: &'a Path,
    pub config: &'a AgendaConfig,
    pub with_art: bool,
    /// Project workspace (config + images); when set, overrides `resolve_data_dir(root)`.
    pub data_dir: Option<&'a Path>,
}
