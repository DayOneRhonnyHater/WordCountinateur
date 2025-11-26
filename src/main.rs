use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 3 {
        eprintln!("Usage: {} -c <fichier>", args[0]);
        return;
    }
    
    let option = &args[1];
    let filename = &args[2];
    
    if option == "-c" {
        let content = fs::read_to_string(filename)
            .expect("Erreur de lecture du fichier");
        let byte_count = content.len();
        println!("{} {}", byte_count, filename);
    }

    if option == "-l" {
    let content = fs::read_to_string(filename)
        .expect("Erreur de lecture du fichier");
    let line_count = content.lines().count();
    println!("{} {}", line_count, filename);
    }

    if option == "-w" {
    let content = fs::read_to_string(filename)
        .expect("Erreur de lecture du fichier");
    let word_count = content.split_whitespace().count();
    println!("{} {}", word_count, filename);
    }

    if args.len() < 2 {
    eprintln!("Usage: {} [option] <fichier>", args[0]);
    return;
    }

    let (option, _filename) = if args.len() == 2 {
        ("default", args[1].as_str())
    } else {
        (args[1].as_str(), args[2].as_str())
    };

    if option == "default" || option.starts_with("-") == false {
        // Mode par défaut : afficher -c, -l, -w
    }
    
}
