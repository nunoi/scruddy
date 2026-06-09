pub mod conf {
    use config::{Config, File, FileFormat};
    use std::sync::OnceLock;

    static CONFIG: OnceLock<Conf> = OnceLock::new();

    #[derive(Debug, serde::Deserialize)]
    pub struct Conf {
        pub source: String,
        pub dest: String,
        pub ignore: Vec<String>,
    }

    pub fn get_conf() -> &'static Conf {
        let cfg = Config::builder()
            .add_source(File::with_name("config/settings"))
            .build()
            .unwrap();

        CONFIG.get_or_init(|| {
            let conf = match cfg.try_deserialize::<Conf>() {
                Ok(res) => res,
                Err(e) => {
                    panic!("ERROR: {}", e);
                }
            };
            conf
        })
    }

    /*
        CONFIG.get_or_init(|| {
            AppConfig {
                host: String::from("127.0.0.1"),
                port: 8080,
            }
        })
    */

    #[test]
    fn test_file() {
        let c = Config::builder()
            .add_source(File::from_str(
                r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = ["classdojo"]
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
                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let _conf: Conf = c.try_deserialize().unwrap();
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
}
