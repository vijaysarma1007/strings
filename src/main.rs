use std::io;

fn main() {
    let pirate = "Bloodhook";

    let empty = String::new();

    let sailer = String::from("sailer");

    let bad_guy = pirate.to_string();

    let indexing = &bad_guy[0..1];

    let mut full_name = String::from("Slyvester");
    let last_name = "Stallone";
    full_name.push(' ');
    full_name.push_str(last_name);

    let first_name = String::from("Slyvester");
    let last_name = String::from("Stallone");

    //let full_name = first_name + &last_name;

    //println!("full name : {}", full_name);

    let icon = format!("{first_name} {last_name}");
    println!("{icon}");

    let music_genres = "       Rock,Metal,Country,Rap     ";
    println!("{}", music_genres.trim());
    println!("{}", music_genres.trim_end());
    println!("{}", music_genres.trim_start());

    println!("{}", music_genres.to_uppercase());
    println!("{}", music_genres.to_lowercase());

    println!("{}", music_genres.replace("a", "@"));

    let genres: Vec<&str> = music_genres.split(",").collect();
    println!("{:?}", genres);

    let mut name = String::new();
    println!("name is your name");
    match io::stdin().read_line(&mut name) {
        Ok(_) => println!("hello {}", name.trim()),
        Err(message) => println!("there wan an error: {message}"),
    }
    println!("Hello, {}", name.trim());
}
