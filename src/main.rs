use clap::Parser;
use serde::Deserialize;
use shellexpand::full;
use std::{
    collections::HashMap,
    fs::{self, create_dir_all, File},
    path::PathBuf,
};

#[derive(Parser)]
#[command(version)]
struct Args {
    #[arg(short, long)]
    preset: String,
}

#[derive(Deserialize)]
struct Config {
    name: String,
    create_in_place: Option<bool>,
    project: Project,
    license: Option<License>,
}

#[derive(Deserialize)]
struct Project {
    #[serde(flatten)]
    directories: Directory,
}

#[derive(Deserialize)]
struct Directory {
    files: Vec<String>,
    #[serde(flatten)]
    directories: HashMap<String, Directory>,
}

#[derive(Deserialize)]
struct License {
    #[serde(rename = "type")]
    // license_type: LicenseType,
    license_type: String,
}

fn main() {
    let raw_config_path = full("${XDG_CONFIG_HOME:-~/.config}/fire-starter")
        .expect("Either $XDG_CONFIG_HOME or ~/.config should exist");
    let config_path = PathBuf::from(raw_config_path.as_ref());

    if !config_path.exists() {
        first_time_setup(&config_path);
    }

    let args = Args::parse();

    create_project(config_path, &args.preset);
}

fn first_time_setup(config_path: &PathBuf) {
    println!("Creating default configs in {}", &config_path.display());
    create_dir_all(&config_path).expect("Error creating config path");

    if let Err(e) = fs::copy("example.toml", config_path.join("example.toml")) {
        panic!("Couldn't create example template: {}", e);
    }

    if !config_path.join("example.toml").exists() {
        panic!("Example.toml doesn't exist")
    }

    if !config_path.join("licenses").exists() {
        let _ = fs::create_dir_all(config_path.join("licenses"));
    }

    if let Err(e) = fs::copy("licenses/MIT", config_path.join("licenses").join("MIT")) {
        panic!("Couldn't create example license: {}", e);
    }

    if !config_path.join("licenses/MIT").exists() {
        panic!("licenses/MIT doesn't exist");
    }
}

fn create_project(config_path: PathBuf, preset: &str) {
    let config = get_config(&config_path, preset);

    let working_path = get_working_path(&config.create_in_place.unwrap_or(false));

    let path = if config.create_in_place.unwrap_or(false) {
        PathBuf::from(".")
    } else {
        // TODO: Ask for project name
        println!("Project name: ");
        let mut project_name = String::new();
        std::io::stdin()
            .read_line(&mut project_name)
            .expect("Failed to read project name from input");
        let project_name = project_name.trim();
        PathBuf::from(project_name)
    };

    if config.name == "licenses" {
        panic!("Illegal project name {}", config.name);
    }

    let project_path = working_path.join(&path);

    if project_path.exists() {
        panic!(
            "Project directory already exists: {}",
            &project_path.display()
        );
    }

    if let Err(e) = fs::create_dir(project_path) {
        panic!(
            "Couldn't create directory in {}: {}",
            working_path.to_str().unwrap(),
            e
        );
    };

    let current_working_path = working_path.join(path);

    if let Some(license) = config.license {
        copy_license(&config_path, &current_working_path, license);
    }

    create_folder_structure(
        &config.project.directories,
        &config_path,
        &config.name,
        current_working_path,
    );
}

fn get_working_path(create_in_place: &bool) -> PathBuf {
    if *create_in_place {
        std::env::current_dir().expect("failed to get current directory")
    } else {
        println!("Project path: ");
        let mut project_path = String::new();
        std::io::stdin()
            .read_line(&mut project_path)
            .expect("Failed to read project path from input");
        let project_path = project_path.trim();
        let project_path = full(project_path).expect("Failed to expand project path env variables");
        println!("{}", PathBuf::from(project_path.as_ref()).display());
        PathBuf::from(project_path.as_ref())
    }
}

fn get_config(config_path: &PathBuf, preset: &str) -> Config {
    let config_file = config_path.join(format!("{preset}.toml"));
    if !config_file.exists() {
        panic!(
            "Preset {} doesn't exist in config directory, tried {}",
            preset,
            config_file.to_str().unwrap()
        );
    }
    let config_file_data =
        fs::read_to_string(config_file).expect("Should be able to read preset file");
    toml::from_str(&config_file_data).unwrap()
}

fn copy_license(config_path: &PathBuf, current_working_path: &PathBuf, license: License) {
    let licenses_path = config_path.join("licenses");

    fs::create_dir_all(&licenses_path).expect("Failed to create licenses");

    if let Err(e) = fs::copy(
        // licenses_path.join(&license.license_type),
        licenses_path.join(&license.license_type),
        current_working_path.join("LICENSE"),
    ) {
        println!("Failed to copy license file: {}", e);
    }
}

fn create_folder_structure(
    root: &Directory,
    config_path: &PathBuf,
    config_name: &str,
    current_working_path: PathBuf,
) {
    for file in &root.files {
        println!("{}", file);

        if config_path.join(&config_name).join(&file).exists() {
            let source = config_path.join(&config_name).join(&file);
            let destination = current_working_path.join(&file);
            if let Err(e) = fs::copy(&source, &destination) {
                println!("Failed to copy {}: {}", file, e);
            }
            continue;
        }

        if let Err(e) = File::create_new(current_working_path.join(&file)) {
            println!("Failed to create {}: {}", file, e)
        }
    }

    for (name, directory) in &root.directories {
        if name != "root" {
            fs::create_dir_all(&current_working_path.join(&name))
                .expect("Failed to create directory");
        }
        create_folder_structure(
            &directory,
            &config_path,
            &config_name,
            current_working_path.join(name),
        );
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_creates_dotconfig() {
        main();
        let raw_config_path = full("${XDG_CONFIG_HOME:-~/.config}/fire-starter")
            .expect("Either $XDG_CONFIG_HOME or ~/.config should exist");
        let config_path = PathBuf::from(raw_config_path.as_ref());
        assert_eq!(config_path.exists(), true);
        let _ = fs::remove_dir_all("/home/nxtperfect/.config/fire-starter");
    }

    #[test]
    fn test_copies_example_toml() {
        main();
        let raw_config_path = full("${XDG_CONFIG_HOME:-~/.config}/fire-starter")
            .expect("Either $XDG_CONFIG_HOME or ~/.config should exist");
        let config_path = PathBuf::from(raw_config_path.as_ref());
        assert_eq!(config_path.join("example.toml").exists(), true);
        let _ = fs::remove_dir_all("/home/nxtperfect/.config/fire-starter");
    }

    #[test]
    fn test_creates_example_preset() {
        main();
        let raw_config_path = full("${XDG_CONFIG_HOME:-~/.config}/fire-starter")
            .expect("Either $XDG_CONFIG_HOME or ~/.config should exist");
        let config_path = PathBuf::from(raw_config_path.as_ref());
        assert_eq!(config_path.join("src").exists(), true);
        let _ = fs::remove_dir_all("/home/nxtperfect/.config/fire-starter");
    }
}
