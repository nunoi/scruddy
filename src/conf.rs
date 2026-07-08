use std::{fs, path::PathBuf, process::exit};

use config::{Config, File, FileFormat};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Conf {
    // directory where scripts are located
    pub dscripts: String,
    // directory where links are located
    pub dlinks: String,
    pub theme: String,
    pub min_depth: usize,
    pub max_depth: usize,
    pub ignore: Vec<String>,
}

pub struct AppConf {
    pub conf: Conf,
    pub config_file: PathBuf,
    pub is_initialized: bool,
}

impl AppConf {
    pub fn new() -> AppConf {
        Self {
            conf: Conf {
                dscripts: String::from("/home/user/scripts_dir"),
                dlinks: String::from("/home/user/bin"),
                theme: String::from("CatppuccinMocha"),
                min_depth: 1,
                max_depth: 2,
                ignore: [].to_vec(),
            },
            config_file: AppConf::get_default_config_file(),
            is_initialized: true,
        }
    }

    pub fn load_conf(&mut self, cfg_str: Option<&str>) {
        let cfg: Config;
        let config_str: String;

        if let Some(s) = cfg_str {
            config_str = s.to_string();
        } else {
            println!("Loading config file: {:?}", self.config_file);
            config_str = match fs::read_to_string(&self.config_file) {
                Ok(s) => s,
                Err(_e) => {
                    let toml = toml::to_string(&self.conf);
                    match toml {
                        Ok(s) => s,
                        Err(ee) => panic!("ERROR: {}", ee),
                    };
                    println!(
                        "Error: configuration file {:?} not found.",
                        &self.config_file
                    );
                    println!("\nPlease create it with the following format:");
                    self.pretty_print();
                    println!("\nExiting program due to lack of configuration file.");
                    exit(0);
                }
            };
        }

        cfg = match Config::builder()
            .add_source(File::from_str(&config_str, FileFormat::Toml))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                panic!("ERROR: {}", e);
            }
        };

        self.conf = match cfg.try_deserialize::<Conf>() {
            Ok(res) => res,
            Err(e) => {
                panic!("ERROR: {}", e);
            }
        };
    }

    fn get_default_config_file() -> PathBuf {
        let mut f = AppConf::get_app_config_path();
        f.push("settings.toml");
        f
    }

    fn get_app_config_path() -> PathBuf {
        let mut path = match dirs_next::config_dir() {
            Some(p) => p,
            None => panic!("Configuration path not found"),
        };
        path.push("scruddy");
        // match std::fs::create_dir_all(&path) {
        //     Ok(_a) => (),
        //     Err(e) => panic!("ERROR: {}", e),
        // }
        // Ok(path)
        path
    }

    pub fn get_conf(&self) -> Conf {
        self.conf.clone()
    }

    pub fn pretty_print(&self) {
        let toml = toml::to_string_pretty(&self.conf).unwrap();
        println!("\n##### start example config\n");
        println!("{}", toml);
        println!("##### end example config");
    }
}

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
min_depth = "1"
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
