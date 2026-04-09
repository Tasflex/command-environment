use std::env;

use std::fs;

use std::error::Error;

pub struct Config{
   pub search_name : String,
   pub file_name : String,
   pub ignore_case : bool,
}


impl Config{
    pub fn build(args : &[String]) -> Result<Config, & 'static str>{
        if args.len() < 3 {
            return Err("Not enough arguments")
        }
        let search_name = args[1].clone();
        let file_name = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config{search_name, file_name, ignore_case})
    }
}

pub fn run(config : Config) -> Result<(), Box<dyn Error>>{
    let content = fs::read_to_string(config.file_name)?;

    let results = if config.ignore_case{
        search_case_insensitive(&config.search_name, &content)
    }else{
        search(&config.search_name, &content)
    };

    for line in results{
        println!("{line}")
    }

    Ok(())

}


// * Search case Sensitive Function

pub fn search<'a>(search_name : & str, content: & 'a str) -> Vec<& 'a str>{
    content
    .lines()
    .filter(|line|line.contains(search_name))
    .collect()
}

// * Case Insensitive Search

pub fn search_case_insensitive<'a>(search_name : &str, content: & 'a str) -> Vec<& 'a str>{
    let search_name = search_name.to_lowercase();
    content
    .lines()
    .filter(|line|line.to_lowercase().contains(&search_name))
    .collect()
    
}

// * Test whether the env is working.
#[cfg(test)]

mod tests{
    use super::*;


    #[test]
    fn case_sensitive(){
        let search_name = "RUst";
        let content = "Rust:\nsafe, fast and efficientn.\n Trust Me";

        assert_eq!(vec!["Rust", "Trust Me"], search_case_insensitive(search_name, content))
    }
}