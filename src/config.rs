use crate::models::ConfigFile;
use colored::Colorize;
use macros_rs::fmt::{crashln, string};
use std::fs;

pub(crate) fn read() -> ConfigFile {
    let contents = match fs::read_to_string("config.yaml") {
        Ok(contents) => contents,
        Err(_) => match fs::read_to_string("config.yml") {
            Ok(contents) => contents,
            Err(err) => crashln!("Cannot find config.\n{}", string!(err).white()),
        },
    };

    match serde_yaml::from_str(&contents).map_err(|err| string!(err)) {
        Ok(parsed) => parsed,
        Err(err) => crashln!("Cannot parse config.\n{}", err.white()),
    }
}
