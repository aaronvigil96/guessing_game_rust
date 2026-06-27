use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Adiviná el número");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut first_try = true;

    loop {
        if first_try {
            println!("Por favor, ingresá el número");
        }else {
            println!("Ingresá otro número");
        }

        first_try = false;

        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Falló al leer la linea");

        let guess:u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Estás ingresando cualquier cosa");
                continue;
            },
        };

        println!("Tu número: {guess}");

        match guess.cmp(&secret_number){
            Ordering::Less => println!("Es más alto"),
            Ordering::Greater => println!("Es más bajo"),
            Ordering::Equal => {
                println!("Ganaste");
                break;
            }
        }
    }
}
