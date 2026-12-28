use serde::Deserialize;
use std::{env, fs, io::ErrorKind, path::PathBuf};

pub(crate) fn directory() -> Option<PathBuf> {
    let base = ["XDG_CONFIG_HOME", "APPDATA"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .find(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .filter(|home| !home.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        })?;
    Some(base.join("misa"))
}

#[derive(Default, Deserialize)]
pub(crate) struct Config {
    pub data: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub artwork: Option<PathBuf>,
    pub desktop_theme: Option<String>,
}

impl Config {
    pub fn load() -> Self {
        let Some(dir) = directory() else {
            return Self::default();
        };
        let file = dir.join("config.jsonc");
        let source = match fs::read_to_string(&file) {
            Ok(source) => source,
            Err(error) if error.kind() == ErrorKind::NotFound => return Self::default(),
            Err(error) => panic!("{}: {error}", file.display()),
        };
        let options = jsonc_parser::ParseOptions {
            allow_loose_object_property_names: false,
            allow_missing_commas: false,
            allow_single_quoted_strings: false,
            allow_extended_string_escapes: false,
            ..Default::default()
        };
        let mut config: Self = jsonc_parser::parse_to_serde_value(&source, &options)
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        for (name, path) in [
            ("data", &mut config.data),
            ("out", &mut config.out),
            ("artwork", &mut config.artwork),
        ] {
            if let Some(path) = path {
                assert!(
                    !path.as_os_str().to_string_lossy().trim().is_empty(),
                    "{}: \"{name}\" must be a non-empty path",
                    file.display()
                );
                *path = dir.join(&*path);
            }
        }
        config
    }

    pub fn compiled_library(&self) -> Option<PathBuf> {
        self.out
            .clone()
            .or_else(|| self.data.as_ref().map(|path| path.join("dist")))
    }
}
