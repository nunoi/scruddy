use std::env;

extern crate walkdir;
// use walkdir::WalkDir;

// extern crate config_rs;
use config::Config;

#[derive(Debug, serde::Deserialize)]
pub struct MySettings {
    source: String,
    dest: String,
    ignore: Option<Vec<String>>,
}

// fn main() -> io::Result<()> {
fn main() {
    // for file in WalkDir::new("/home/nuno/src/bash-scripts/src").into_iter().filter_map(|file| file.ok()) {
    //     println!("{}", file.path().display());
    // }
    // let config_home = var("XDG_CONFIG_HOME")
    //     .or_else(|_| var("HOME").map(|home|format!("{}/.config", home)));
    // println!("{:?}", config_home);

    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let settings = Config::builder()
        .add_source(config::File::with_name("config/settings"))
        .build()
        .unwrap();

    // Print out our settings (as a HashMap)
    println!("{:?}", settings.try_deserialize::<MySettings>());

    // ratatui::run(|terminal| App::default().run(terminal))
}
