mod app;

use std::fs::read_to_string;

use gtk::{glib};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub name: String,
    pub icon_size: i32,
    pub favourites: Vec<String>
}

fn main() -> glib::ExitCode {
  
    let json_settings = match read_to_string("src/settings.json"){
        Ok(file ) => file,
        Err(error) => panic!("Error while reading settings file: {}", error),
    };
    let s : Settings = match serde_json::from_str(&json_settings){
        Ok(s) => s,
        Err(error) => panic!("Error whil parsing settings file {}", error),
    };
    
    // eprintln!("{}", s.name);
    // eprintln!("{:#?}", s.favourites);

    let app: app::App = app::App::new("application_launcher",s);
    
    app.run()
    
}