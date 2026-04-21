use std::fs::File;
use std::env::home_dir;
use std::io::{self, BufRead};
use io::{Result, BufReader};
use regex::Regex;
use dialoguer::FuzzySelect;
use std::process::Command;
use std::os::unix::process::CommandExt;

fn read_config_hosts() -> Vec<String> {  
    let mut hosts = vec![];
    let path = home_dir()
        .expect("Home directory not found")
        .join(".ssh")
        .join("config");

    let _file = File::open(path).expect("Could not open users .ssh/config file");
    let _regex = Regex::new(r"^Host +(.+)$").unwrap();

    for _line in BufReader::new(_file).lines().map_while(Result::ok) {
        if let Some(_captures) = _regex.captures(&_line) {
            let _host = _captures.get(1).unwrap().as_str();
            match _host {
                "*" => continue,
                _ => hosts.push(String::from(_host))
            }            
        }
    }

    hosts.sort();
    hosts
}

fn main() {
    let _hosts = read_config_hosts();
    let _selection = FuzzySelect::new()
        .with_prompt("Select host")
        .items(&_hosts)
        .interact()
        .unwrap();

    let _ = Command::new("ssh")
        .arg(&_hosts[_selection])
        .exec();
}
