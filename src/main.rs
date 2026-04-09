use command_environment::{Config, run};

use std::env;

use std::process;


fn main(){
    let args : Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err|{
        eprintln!("Problem parsing Arguments, {}", err);
        process::exit(1)
    });

    println!("Searchimg for {}", config.search_name);
    println!("Looking for {}", config.file_name);

    if let Err(e) = run(config){
        eprintln!("Application error {}", e);
        process::exit(1);
    }
}