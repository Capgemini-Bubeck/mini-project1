use std::ffi::OsString;

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::io::{Error, ErrorKind};

#[allow(non_camel_case_types)]
enum CrabStatus {
    available,
    maintenance,
    retired,
}

struct Common {
    name: String,
    manufacturer: String,
    serial_number: String,
    status: CrabStatus,
}

struct Drone {
    model: String,
    battery_capacity_mah: u32,
    flight_hours: f64,
}
#[allow(non_camel_case_types)]
enum DriveType {
    wheels,
    tracks,
}

struct Rover {
    drive_type: DriveType,
    mileage_km: f64,
    operating_hours: f64,
}

enum DeviceType {
    Rover(Rover),
    Drone(Drone),
}

struct CrabEntry {
    id: String,
    common: Common,
    device: DeviceType,
}

use std::env::args_os;
use std::path::Path;
fn parse_arguments() -> Result<OsString, Error> {
    let args: Vec<OsString> = args_os().collect();
    if args.len() > 0 {
        match args.get(1) {
            Some(path) => {
                if Path::new(path).is_dir() {
                    Ok(path.to_owned())
                } else {
                    Err(Error::new(
                        ErrorKind::NotADirectory,
                        path.to_owned()
                            .into_string()
                            .unwrap_or("Argument MUST be a directory".to_owned()),
                    ))
                }
            }
            None => Err(Error::new(
                ErrorKind::NotADirectory,
                "Must supply an argument",
            )),
        }
    } else {
        Err(Error::new(
            ErrorKind::Unsupported,
            "Must supply an argument",
        ))
    }
}

fn print_program_help() {
    println!("Usage: mini-project1 [DIRECTORY]");
    println!("Parse .crab files in teh Directory and export");
    println!("valid entries into a TSV file.");
    println!(" ");
    println!("Mandatory argument:");
    println!("[DIRECTORY] must be a directory");
}

fn parse_files(path: &OsString) -> Result<Vec<CrabEntry>, Error> {
    let files = list_directory(path);
    let entries: Vec<CrabEntry> = vec![];
    for file in files {}

    Ok(entries)
}

fn list_directory(path: &OsString) -> Vec<OsString> {
    let files = vec![];

    files
}

fn main() -> Result<(), Error> {
    let directory: OsString;
    match parse_arguments() {
        Ok(dir) => directory = dir,
        Err(e) => {
            print_program_help();
            return Err(e);
        }
    }

    let entries = parse_files(&directory);

    println!("Hello, world!");
    Ok(())
}
