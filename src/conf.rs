use std::env::var;

use config::{Config, File, FileFormat};

#[derive(Debug, serde::Deserialize)]
pub struct Conf {
    pub source: String,
    pub dest: String,
    pub theme: String,
    pub ignore: Vec<String>,
}

pub fn get_conf(cfg_str: Option<&str>) -> Conf {
    let cfg: Config;

    if let Some(s) = cfg_str {
        cfg = Config::builder()
            .add_source(File::from_str(s, FileFormat::Toml))
            .build()
            .unwrap();
    } else {
        let config_home =
            var("XDG_CONFIG_HOME").or_else(|_| var("HOME").map(|home| format!("{}/.config", home)));
        let config_file = format!("{}/scruddy/settings.toml", config_home.unwrap());
        println!("Config file: {:?}", config_file);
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

    let conf = match cfg.try_deserialize::<Conf>() {
        Ok(res) => res,
        Err(e) => {
            panic!("ERROR: {}", e);
        }
    };
    conf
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

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = ["classdojo"]

theme = "CatppuccinMocha"
                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let conf: Conf = c.try_deserialize().unwrap();
        println!("{:?}", conf);
        assert_eq!(conf.source, "~/src/bash-scripts/src");
        assert_eq!(conf.dest, "~/bin");
        assert_eq!(conf.ignore[0], "classdojo");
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
