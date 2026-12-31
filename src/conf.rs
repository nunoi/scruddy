use std::{
    fmt,
    path::PathBuf,
    sync::{OnceLock, RwLock},
};

use clapfig::{Clapfig, Schema};
use crossterm::style::Stylize;
use serde::{Deserialize, Serialize};

use crate::{APPNAME, Arguments};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Schema)]
pub struct AppConf {
    // directory where scripts are located
    #[clapfig(default = "scripts_dir")]
    pub dscripts: String,
    // directory where links are located
    #[clapfig(default = "links_dir")]
    pub dlinks: String,
    // theme
    #[clapfig(default = "CatppuccinMocha")]
    pub theme: String,
    // maximum depth to follow subdirs - using 1 will not enter subdirs
    #[clapfig(default = 2)]
    pub max_depth: usize,
    // list of directories to ignore
    #[clapfig(default = ["/some/dir/ignored1", "/some/dir/ignored2" ])]
    pub ignore: Vec<String>,
}

#[derive(Debug)]
pub struct RuntimeConf {
    pub dscripts: PathBuf,
    pub dlinks: PathBuf,
    pub max_depth: usize,
    pub ignore: Vec<String>,
    current_theme: RwLock<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Configuration file not found: {0}")]
    File(PathBuf),

    #[error("Failed to determine configuration filename")]
    Other(),

    #[error(transparent)]
    Load(#[from] clapfig::ClapfigError),

    #[error("Validation error: {0}")]
    Validation(#[from] ConfigValidationError),

    #[error("Failed to expand path '{path}': {source}")]
    PathExpansion {
        path: String,
        source: shellexpand::LookupError<std::env::VarError>,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigValidationError {
    #[error("max_depth must be greater than zero")]
    InvalidMaxDepth,

    #[error("scripts directory '{0}' not found")]
    InvalidScriptsDirectory(String),

    #[error("links directory '{0}' not found")]
    InvalidLinksDirectory(String),

    #[error("unsupported theme: {0}")]
    InvalidTheme(String),
}

static CONF: OnceLock<RuntimeConf> = OnceLock::new();

impl Clone for RuntimeConf {
    fn clone(&self) -> Self {
        Self {
            dscripts: self.dscripts.clone(),
            dlinks: self.dlinks.clone(),
            max_depth: self.max_depth,
            ignore: self.ignore.clone(),
            current_theme: RwLock::new(
                self.current_theme
                    .read()
                    .expect("Theme lock poisoned")
                    .clone(),
            ),
        }
    }
}

impl From<AppConf> for RuntimeConf {
    fn from(ac: AppConf) -> Self {
        Self {
            dscripts: PathBuf::from(ac.dscripts),
            dlinks: PathBuf::from(ac.dlinks),
            current_theme: RwLock::new(ac.theme),
            max_depth: ac.max_depth,
            ignore: ac.ignore,
        }
    }
}

impl fmt::Display for RuntimeConf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "    {}\t\t{}",
            "scripts directory".yellow(),
            self.dscripts.to_string_lossy().green()
        )?;
        writeln!(
            f,
            "    {}\t\t{}",
            "links directory".yellow(),
            self.dlinks.to_string_lossy().green()
        )?;
        writeln!(
            f,
            "    {}\t\t\t{}",
            "max depth".yellow(),
            self.max_depth.to_string().green()
        )?;
        writeln!(
            f,
            "    {}\t\t\t{}",
            "ignore list".yellow(),
            self.ignore.join(",").green()
        )?;
        writeln!(
            f,
            "    {}\t\t\t{}",
            "theme".yellow(),
            self.current_theme.read().unwrap().as_str().green()
        )?;
        write!(f, "")
    }
}

impl RuntimeConf {
    /// Read the current mutable theme.
    pub fn theme(&self) -> String {
        self.current_theme
            .read()
            .expect("Theme lock poisoned")
            .clone()
    }

    /// Update the theme at runtime.
    pub fn set_theme(&self, new_theme: impl Into<String>) {
        *self.current_theme.write().expect("Theme lock poisoned") = new_theme.into();
    }
}

impl AppConf {
    pub fn validate(&self) -> Result<(), ConfigValidationError> {
        if self.max_depth == 0 {
            return Err(ConfigValidationError::InvalidMaxDepth);
        }

        if !PathBuf::from(&self.dscripts).is_dir() {
            return Err(ConfigValidationError::InvalidScriptsDirectory(
                self.dscripts.clone(),
            ));
        }

        if !PathBuf::from(&self.dlinks).is_dir() {
            return Err(ConfigValidationError::InvalidLinksDirectory(
                self.dlinks.clone(),
            ));
        }

        Ok(())
    }
}

/// Access the loaded configuration anywhere in the app.
pub fn get() -> &'static RuntimeConf {
    CONF.get().expect("Config must be initialized at startup")
}

fn load_app_config(args: &Arguments) -> Result<AppConf, ConfigError> {
    let mut cfg = Clapfig::typed::<AppConf>()
        .app_name(APPNAME)
        .cli_overrides_from(args)
        .load()?;

    expand_config_paths(&mut cfg)?;

    cfg.validate()?;

    Ok(cfg)
}

fn expand_config_paths(cfg: &mut AppConf) -> Result<(), ConfigError> {
    cfg.dscripts = expand_path(&cfg.dscripts)?;
    cfg.dlinks = expand_path(&cfg.dlinks)?;

    cfg.ignore = cfg
        .ignore
        .iter()
        .map(|path| expand_path(path))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(())
}

pub fn init_config(args: &Arguments) -> Result<&'static RuntimeConf, ConfigError> {
    if let Some(conf) = CONF.get() {
        return Ok(conf);
    }

    // if config file does not exist print sample config and exit
    let config_path = get_config_filename()?;

    if !config_path.is_file() {
        print_sample_config();
        return Err(ConfigError::File(config_path));
    }

    let cfg = load_app_config(args)?;

    Ok(CONF.get_or_init(|| RuntimeConf::from(cfg)))
}

fn get_app_config_filename() -> String {
    format!("{APPNAME}.toml")
}

fn get_app_config_path() -> Result<PathBuf, ConfigError> {
    let mut path = dirs_next::config_dir().ok_or(ConfigError::Other())?;

    path.push(APPNAME);
    Ok(path)
}

pub fn get_config_filename() -> Result<PathBuf, ConfigError> {
    let mut path = get_app_config_path()?;
    path.push(get_app_config_filename());
    Ok(path)
}

fn expand_path(path: &str) -> Result<String, ConfigError> {
    shellexpand::full(path)
        .map(|s| s.into_owned())
        .map_err(|source| ConfigError::PathExpansion {
            path: path.to_string(),
            source,
        })
}

fn load_sample_config() -> Result<AppConf, ConfigError> {
    let mut cfg = Clapfig::typed::<AppConf>()
        .app_name(APPNAME)
        .layer_order(vec![clapfig::Layer::Cli])
        .load()?;

    expand_config_paths(&mut cfg)?;

    Ok(cfg)
}

// This is used only when config file does not exist
// We need to init config to create and print example config
pub fn print_sample_config() {
    let conf = match load_sample_config() {
        Ok(mut c) => {
            c.dscripts = default_scripts_dir();
            c.dlinks = default_links_dir();
            c
        }
        Err(err) => {
            eprintln!("Failed to load configuration defaults: {}", err);
            return;
        }
    };
    // println!("\nConfiguration file not found - exiting program");
    println!("\nYou can use this example to create your configuration file");
    match toml::to_string_pretty(&conf) {
        Ok(toml) => {
            println!("\n##### start example config\n");
            println!("{}", toml);
            println!("##### end example config\n");
        }
        Err(err) => {
            eprintln!("Failed to serialize configuration: {}", err);
        }
    }
}

fn default_scripts_dir() -> String {
    dirs_next::home_dir()
        .unwrap_or_default()
        .join("scripts_dir")
        .to_string_lossy()
        .into_owned()
}

fn default_links_dir() -> String {
    dirs_next::home_dir()
        .unwrap_or_default()
        .join("links_dir")
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    fn create_test_config() -> AppConf {
        AppConf {
            dscripts: "/tmp/scripts".to_string(),
            dlinks: "/tmp/bin".to_string(),
            max_depth: 2,
            ignore: vec!["/tmp/ignored1".to_string()],
            theme: "CatppuccinMocha".into(),
        }
    }

    #[test]
    fn test_defaults() {
        let conf = load_sample_config().expect("Failed to load default configuration");

        assert_eq!(conf.dscripts, "/home/user/scripts_dir");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.theme, "CatppuccinMocha");
        assert_eq!(conf.max_depth, 2);
        assert_eq!(
            conf.ignore,
            vec!["/some/dir/ignored1", "/some/dir/ignored2"]
        );
    }

    #[test]
    fn test_runtime_theme() {
        let conf = RuntimeConf::from(create_test_config());

        assert_eq!(conf.theme(), "CatppuccinMocha");

        conf.set_theme("Dracula");

        assert_eq!(conf.theme(), "Dracula");
    }

    #[test]
    fn test_runtime_theme_multiple_updates() {
        let conf = RuntimeConf::from(create_test_config());

        conf.set_theme("Dracula");
        assert_eq!(conf.theme(), "Dracula");

        conf.set_theme("Nord");
        assert_eq!(conf.theme(), "Nord");

        conf.set_theme(String::from("Gruvbox"));
        assert_eq!(conf.theme(), "Gruvbox");
    }

    #[test]
    fn test_runtime_conf_clone() {
        let conf = RuntimeConf::from(create_test_config());

        conf.set_theme("Nord");

        let cloned = conf.clone();

        // Clone preserves the current runtime theme.
        assert_eq!(cloned.theme(), "Nord");

        // Configuration data is copied.
        assert_eq!(cloned.dscripts, conf.dscripts);
        assert_eq!(cloned.dlinks, conf.dlinks);
        assert_eq!(cloned.max_depth, conf.max_depth);
        assert_eq!(cloned.ignore, conf.ignore);

        // The locks are independent.
        cloned.set_theme("Dracula");

        assert_eq!(cloned.theme(), "Dracula");
        assert_eq!(conf.theme(), "Nord");
    }

    #[test]
    fn test_config_filename() {
        let filename = get_config_filename().expect("Failed to determine configuration filename");

        assert_eq!(
            filename.file_name().unwrap().to_str().unwrap(),
            &format!("{}.toml", APPNAME)
        );

        assert_eq!(
            filename
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap(),
            APPNAME
        );
    }

    #[test]
    fn test_invalid_cli_argument() {
        let result = Arguments::try_parse_from(["scruddy", "--BADOPTION"]);

        assert!(result.is_err());
    }

    #[test]
    fn test_expand_path_without_tilde() {
        let path = expand_path("/tmp/scripts").unwrap();

        assert_eq!(path, "/tmp/scripts");
    }

    #[test]
    fn test_expand_path_with_tilde() {
        let path = expand_path("~/scripts").unwrap();

        let home = dirs_next::home_dir().unwrap();

        assert_eq!(PathBuf::from(path), home.join("scripts"));
    }

    #[test]
    fn test_expand_path_with_env() {
        let path = expand_path("$HOME/scripts").unwrap();

        let home = dirs_next::home_dir().unwrap();

        assert_eq!(PathBuf::from(path), home.join("scripts"));
    }

    #[test]
    fn test_expand_path_with_undefined_env() {
        let result = expand_path("$SCRUDDY_TEST_UNDEFINED_92831/scripts");

        assert!(result.is_err());
    }

    #[test]
    fn test_expand_path_relative() {
        assert_eq!(expand_path("scripts").unwrap(), "scripts");
    }

    #[test]
    fn test_expand_path_empty() {
        assert_eq!(expand_path("").unwrap(), "");
    }

    #[test]
    fn test_config_serialization_round_trip() {
        let conf = create_test_config();

        let serialized = toml::to_string(&conf).unwrap();
        let deserialized: AppConf = toml::from_str(&serialized).unwrap();

        assert_eq!(deserialized, conf);
    }

    #[test]
    fn test_load_app_config_cli_overrides() {
        let args = Arguments::try_parse_from([
            "scruddy",
            "--dscripts",
            "/tmp/custom_scripts",
            "--dlinks",
            "/tmp/custom_bin",
            "--theme",
            "Nord",
            "--max-depth",
            "5",
            "--ignore",
            "/tmp/ignored",
        ])
        .unwrap();

        let conf = load_app_config(&args).unwrap();

        assert_eq!(conf.dscripts, "/tmp/custom_scripts");
        assert_eq!(conf.dlinks, "/tmp/custom_bin");
        assert_eq!(conf.theme, "Nord");
        assert_eq!(conf.max_depth, 5);
        assert_eq!(conf.ignore, vec!["/tmp/ignored"]);
    }

    #[test]
    fn test_expand_config_paths() {
        let mut conf = create_test_config();

        let _ = expand_config_paths(&mut conf);

        assert_eq!(PathBuf::from(&conf.dscripts), PathBuf::from("/tmp/scripts"));
        assert_eq!(PathBuf::from(&conf.dlinks), PathBuf::from("/tmp/bin"));
        assert_eq!(
            PathBuf::from(&conf.ignore[0]),
            PathBuf::from("/tmp/ignored1")
        );
    }

    #[test]
    fn test_runtime_theme_does_not_change_persistent_config() {
        let conf = create_test_config();
        let runconf = RuntimeConf::from(conf.clone());

        let original = conf.theme.clone();

        runconf.set_theme("Dracula");

        assert_eq!(runconf.theme(), "Dracula");
        assert_eq!(conf.theme, original);
    }
}
