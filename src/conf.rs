use std::{env::var, process::exit};

use config::{Config, File, FileFormat};
use ratatui_themes::ThemeName;

use crate::Arguments;

#[derive(Debug, serde::Deserialize)]
pub struct Conf {
    pub source: String,
    pub dest: String,
    pub theme: String,
    pub min_depth: usize,
    pub max_depth: usize,
    pub ignore: Vec<String>,
}

pub struct AppConf {
    pub conf: Conf,
    pub is_initialized: bool,
}

impl Default for AppConf {
    fn default() -> Self {
        // let source = String::from("");
        // let tname = String::from("");
        // let theme = String::from("CatppuccinMocha");
        // let min_depth: = 1;
        // let max_depth:= 2;
        Self {
            conf: Conf {
                source: String::from("/home/user/source"),
                dest: String::from("/home/user/bin"),
                theme: String::from("CatppuccinMocha"),
                min_depth: 1,
                max_depth: 2,
                ignore: [].to_vec(),
            },
            is_initialized: true,
        }
    }
}

impl AppConf {
    pub fn load_conf(mut self, cfg_str: Option<&str>) -> Self {
        let cfg: Config;

        if let Some(s) = cfg_str {
            cfg = Config::builder()
                .add_source(File::from_str(s, FileFormat::Toml))
                .build()
                .unwrap();
        } else {
            let config_home = var("XDG_CONFIG_HOME")
                .or_else(|_| var("HOME").map(|home| format!("{}/.config", home)));
            // let config_file = format!("{}/scruddy/settings.toml", config_home.unwrap());
            let config_file = format!("config/settings.toml");
            // println!("Config file: {:?}", config_file);
            cfg = match Config::builder()
                .add_source(File::with_name(&config_file))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    panic!("ERROR: {}", e);
                }
            };
        }

        self.conf = match cfg.try_deserialize::<Conf>() {
            Ok(res) => res,
            Err(e) => {
                panic!("ERROR: {}", e);
            }
        };
        self
    }

    pub fn get_conf(self) -> Conf {
        self.conf
    }

    pub fn update(&mut self, args: &Arguments) {
        if let Some(min) = args.min_depth {
            self.conf.min_depth = min;
        }
        if let Some(max) = args.max_depth {
            self.conf.max_depth = max;
        }
        if let Some(theme) = &args.theme {
            if theme == "list" {
                println!("Available themes: ");
                for theme in ThemeName::all() {
                    println!("{}", theme.display_name());
                }
                exit(0);
            }
            self.conf.theme = theme.to_string();
        }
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
source = "/home/user/src/bash-scripts/src"
dest = "/home/user/bin"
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
        assert_eq!(conf.source, "/home/user/src/bash-scripts/src");
        assert_eq!(conf.dest, "/home/user/bin");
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

source = "~/src/bash-scripts/src"

dest = "~/bin"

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
