use serde::Deserialize;
use std::{
    fs::{self, create_dir_all, File},
    path::Path,
};

#[derive(Deserialize)]
struct Config {
    name: String,
    create_in_place: Option<bool>,
    project: Files,
    license: Option<License>,
}

#[derive(Deserialize)]
struct Files {
    files: Vec<String>,
}

#[derive(Deserialize)]
struct License {
    #[serde(rename = "type")]
    license_type: String,
}

const CONFIG_PATH: &Path = Path::new("~/.config/fire-starter");

fn main() {
    println!("Hello, world!");
    if CONFIG_PATH.exists() == true {
        todo!();
    }

    if CONFIG_PATH.exists() == false {
        println!("Create default configs in ~/.config/fire-starter ?");
        println!("Getting to work!");
        let result = create_dir_all(CONFIG_PATH);
        if result.is_err() {
            println!("Error creating director {}", result.unwrap_err());
        }
    }
}

fn create_project(working_path: &Path, preset: &str) {
    // Copy files from .config preset?
    // but how do i know when to use preset vs when to use
    // custom config?
    // but i always have presets in config directory
    // and if it's custom, then you just add it to the dotfiles
    //
    // TODO: read toml file
    // then create files based on the config there
    // but what's the valid toml?
    let config_file = Path::new("~/.config/fire-starter/").join(format!("{preset}.toml"));
    if config_file.exists() == false {
        panic!(
            "Preset {} doesn't exist in config directory, tried {}",
            preset,
            config_file.to_str().unwrap()
        );
    }
    let config_file_data =
        fs::read_to_string(config_file).expect("Should be able to read preset file");
    let config: Config = toml::from_str(&config_file_data).unwrap();
    let path = if config.create_in_place == Some(true) {
        &config.name
    } else {
        ""
    };

    if config.create_in_place == Some(true) {
        let _file = File::create(working_path.join(path));

        if _file.is_err() {
            panic!(
                "Couldn't create file folder in {}",
                working_path.to_str().unwrap()
            );
        }
    }
    let current_working_path = working_path.join(path);
    for file in config.project.files {
        println!("{}", file);
        let _t = file.split(".").collect();
        if _t.get(0) != "" {
            // it's not .gitignore
            // so it's probably src/main.py
            // so now i need to join last two elements
            // and create dir + file
        }
        // for directories .gitignore/ it'll end up as ['.gitignore', '']
        // which is easy to parse
        //
        // for files like src/main.py, it'd be ['src', 'main.py']
        // so i can always check for extension to know i guess
        // if '.' is there then it's a file
        if dirs.contains('') {}
        fs::create_dir_all(file);
    }

    match config.license {
        Some(license) => {
            if let Err(e) = fs::copy(
                current_working_path.join("LICENSE"),
                CONFIG_PATH.join("licenses").join(&license.license_type),
            ) {
                println!("Failed to create license file: {}", e);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;
    // #[test]
    // #[should_panic = "Can't create folder in root without superuser permissions!"]
    // fn test_create_folder_in_wd() {
    //     create_folder("/");
    // }

    #[test]
    fn test_creates_dotconfig() {
        assert_eq!(Path::new("~/.config/fire-starter").exists(), true);
    }
}
