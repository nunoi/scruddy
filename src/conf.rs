use std::{path::PathBuf, sync::OnceLock};

use clapfig::{Clapfig, Schema};
use serde::{Deserialize, Serialize};

use crate::{APPNAME, Arguments};

#[derive(Debug, Deserialize, Serialize, Clone, Schema)]
pub struct AppConf {
    // directory where scripts are located
    #[clapfig(default = "/home/user/scripts_dir")]
    pub dscripts: String,
    // directory where links are located
    #[clapfig(default = "/home/user/bin")]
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

static CONF: OnceLock<AppConf> = OnceLock::new();

/// Access the loaded configuration anywhere in the app.
pub fn get() -> &'static AppConf {
    CONF.get().expect("Config must be initialized at startup")
}

pub fn init_config(args: &Arguments) -> Result<&'static AppConf, clapfig::ClapfigError> {
    let mut cfg = Clapfig::typed::<AppConf>()
        .app_name(APPNAME)
        .cli_overrides_from(&args)
        .load()?;

    cfg.dscripts = PathBuf::from(shellexpand::tilde(&cfg.dscripts).as_ref())
        .to_string_lossy()
        .to_string();
    cfg.dlinks = PathBuf::from(shellexpand::tilde(&cfg.dlinks).as_ref())
        .to_string_lossy()
        .to_string();
    // let cfg = builder.load()?;
    Ok(CONF.get_or_init(|| cfg))
}

pub fn get_config_filename() -> PathBuf {
    let mut f = get_app_config_path();
    f.push(get_cfg_filename());
    f
}

fn get_cfg_filename() -> String {
    format!("{}{}", APPNAME, ".toml")
}

fn get_app_config_path() -> PathBuf {
    let mut path = match dirs_next::config_dir() {
        Some(p) => p,
        None => panic!("Configuration path not found"),
    };
    path.push(APPNAME);
    path
}

// This is used when config file does not exist
// We need to init config to create and print example config
pub fn print_sample_config() {
    let _ = init_config(&Arguments::default());
    let conf = get();
    let toml = toml::to_string(&conf);
    match toml {
        Ok(s) => s,
        Err(ee) => panic!("ERROR: {}", ee),
    };
    println!(
        "Error: configuration file {:?} not found.",
        get_config_filename()
    );
    println!("\nPlease create it with the following format:");
    // print self default config
    let toml = toml::to_string_pretty(&conf).unwrap();
    println!("\n##### start example config\n");
    println!("{}", toml);
    println!("##### end example config");
    println!("\nExiting program due to lack of configuration file.");
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clapfig::Layer;

    use super::*;

    #[test]
    fn test_config_filename() {
        assert!(
            get_config_filename()
                .display()
                .to_string()
                .ends_with(".config/scruddy/scruddy.toml")
        );
    }

    #[test]
    fn test_defaults() {
        let mut builder = Clapfig::typed::<AppConf>().app_name(APPNAME);
        builder = builder.layer_order(vec![Layer::Env, Layer::Cli]);
        let conf: AppConf = builder.load().unwrap();
        assert_eq!(conf.dscripts, "/home/user/scripts_dir");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.ignore, ["/some/dir/ignored1", "/some/dir/ignored2"]);
        assert_eq!(conf.theme, "CatppuccinMocha");
    }

    #[test]
    fn test_file() {
        let cli = Arguments::try_parse_from([
            "scruddy",
            "--dscripts",
            "/home/user/scripts_dir",
            "--dlinks",
            "/home/user/bin",
            "--theme",
            "CatppuccinMocha",
            "--max-depth",
            "2",
            "--ignore",
            "/some/dir/ignored1, /some/dir/ignored2",
        ])
        .unwrap();
        let mut builder = Clapfig::typed::<AppConf>().app_name(APPNAME);
        builder = builder.layer_order(vec![Layer::Env, Layer::Cli]);
        let conf: AppConf = builder.cli_overrides_from(&cli).load().unwrap();
        assert_eq!(conf.dscripts, "/home/user/scripts_dir");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.theme, "CatppuccinMocha");
        assert_eq!(conf.max_depth, 2);
        assert_eq!(conf.ignore, vec!["/some/dir/ignored1, /some/dir/ignored2"]);
    }

    #[test]
    #[should_panic]
    fn test_file_error_parse() {
        let cli = Arguments::try_parse_from([
            "scruddy",
            "--dscripts",
            "/home/user/scripts_dir",
            "--dlinks",
            "/home/user/bin",
            "--BADOPTION",
            "CatppuccinMocha",
            "--max-depth",
            "2",
            "--ignore",
            "/some/dir/ignored1, /some/dir/ignored2",
        ])
        .unwrap();
        let mut builder = Clapfig::typed::<AppConf>().app_name(APPNAME);
        builder = builder.layer_order(vec![Layer::Env, Layer::Cli]);
        let conf: AppConf = builder.cli_overrides_from(&cli).load().unwrap();
        assert_eq!(conf.dscripts, "/home/user/scripts_dir");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.theme, "CatppuccinMocha");
        assert_eq!(conf.max_depth, 2);
        assert_eq!(conf.ignore, vec!["/some/dir/ignored1, /some/dir/ignored2"]);
    }
}
