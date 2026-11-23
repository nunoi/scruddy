use std::{path::PathBuf, sync::OnceLock};

use clapfig::{Clapfig, Schema};
// use log::debug;
use serde::{Deserialize, Serialize};

use crate::Arguments;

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
    let cfg = Clapfig::typed::<AppConf>()
        .app_name("scruddy")
        .cli_overrides_from(&args)
        .load()?;

    // let cfg = builder.load()?;
    Ok(CONF.get_or_init(|| cfg))
}

// impl Default for AppConf {
//     fn default() -> Self {
//         Self::new()
//     }
// }

// impl AppConf {
//     pub fn new() -> AppConf {
//         Self {
//             dscripts: String::from("/home/user/scripts_dir"),
//             dlinks: String::from("/home/user/bin"),
//             theme: String::from("CatppuccinMocha"),
//             max_depth: 2,
//             ignore: [
//                 "/some/dir/ignored1".to_string(),
//                 "/some/dir/ignored2".to_string(),
//             ]
//             .to_vec(),
//         }
//     }
// }

pub fn get_config_filename() -> PathBuf {
    let mut f = get_app_config_path();
    f.push("scruddy.toml");
    f
}

fn get_app_config_path() -> PathBuf {
    let mut path = match dirs_next::config_dir() {
        Some(p) => p,
        None => panic!("Configuration path not found"),
    };
    path.push("scruddy");
    path
}

// This is used when config file does not exist
// We need to init config to print example config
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
/*
#[cfg(test)]
mod tests {
    use super::*;
    use config::FileFormat;

    #[test]
    fn test_file() {
        let c = Config::builder()
            .add_source(File::from_str(
                r#"
title = "scruddy configuration file"
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user/bin"
max_depth = "2"
ignore = [ "classdojo/",
           "legacy/",
           "samba/"
]
                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let conf: Conf = c.try_deserialize().unwrap();
        println!("{:?}", conf);
        assert_eq!(conf.dscripts, "/home/user/src/bash-scripts/src");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.ignore[0], "classdojo/");
        assert_eq!(conf.theme, "CatppuccinMocha");
    }

    #[test]
    #[should_panic]
    fn test_file_error_parse() {
        let c = Config::builder()
            .add_source(File::from_str(
                r#"
title = "scruddy configuration file"

dscripts = "~/src/bash-scripts/src"

dlinks = "~/bin"

igno = ["classdojo"]

theme = "CatppuccinMocha"

                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let _conf: Conf = c.try_deserialize().unwrap();
    }
}

    */

/*
let config_home =
var("XDG_CONFIG_HOME").or_else(|_| var("HOME").map(|home| format!("{}/.config", home)));
println!("{:?}", config_home);
 */
/*
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };
}
     */
