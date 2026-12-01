use std::path::PathBuf;

use derive_getters::Getters;
use derive_new::new;

use crate::shell_script_filename::ShellScriptFilename;

#[derive(Debug, Getters, new, Clone)]
#[allow(clippy::redundant_field_names)]
pub struct Config {
    root_path: PathBuf,
    script_filename: ShellScriptFilename,
}
