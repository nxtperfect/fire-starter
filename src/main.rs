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
    _rest: Option<Box<Files>>,
}

#[derive(Deserialize)]
struct License {
    #[serde(rename = "type")]
    license_type: String,
}

const STR_CONFIG_PATH: &str = "~/.config/fire-starter";

fn main() {
    println!("Hello, world!");
    let config_path: &Path = Path::new(STR_CONFIG_PATH);
    if config_path.exists() == true {
        todo!();
    }

    if config_path.exists() == false {
        println!("Create default configs in ~/.config/fire-starter ?");
        println!("Getting to work!");
        let result = create_dir_all(config_path);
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
    let config_path: &Path = Path::new(STR_CONFIG_PATH);
    let config_file = config_path.join(format!("{preset}.toml"));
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

    if config.name == "licenses" {
        panic!("Illegal project name {}", config.name);
    }

    if config.create_in_place == Some(true) {
        let _dir = fs::create_dir(working_path.join(path));

        if _dir.is_err() {
            panic!(
                "Couldn't create directory in {}",
                working_path.to_str().unwrap()
            );
        }
    }

    let current_working_path = working_path.join(path);
    for file in config.project.files {
        println!("{}", file);
        if file == ".gitignore" {
            if let Err(e) = fs::copy(
                current_working_path.join(".gitignore"),
                config_path.join(&config.name).join(".gitignore"),
            ) {
                println!("Failed to copy gitignore: {}", e);
            }
            continue;
        }

        if current_working_path.join(&file).exists() {
            if let Err(e) = fs::copy(
                current_working_path.join(&file),
                config_path.join(&config.name).join(&file),
            ) {
                println!("Failed to copy {}: {}", file, e);
            }
            continue;
        }

        if let Err(e) = File::create_new(current_working_path.join(&file)) {
            println!("Failed to create {}: {}", file, e)
        }
    }

    match config.license {
        Some(license) => {
            if let Err(e) = fs::copy(
                current_working_path.join("LICENSE"),
                config_path.join("licenses").join(&license.license_type),
            ) {
                println!("Failed to copy license file: {}", e);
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
