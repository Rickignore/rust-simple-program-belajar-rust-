use std::io::{self, Write};

struct MenuItem {
    name: String,
    price: i32,
}

fn main() {
    let food_menu = vec![
        MenuItem { name: String::from("Nasi Goreng"), price: 12000 },
        MenuItem { name: String::from("Ayam Geprek"), price: 10000 },
        MenuItem { name: String::from("Ikan Bakar"), price: 20000 },
        MenuItem { name: String::from("Nasi Bakar"), price: 8000 },
        MenuItem { name: String::from("Cumi Goreng"), price: 17000 },
    ];

    let drink_menu = vec![
        MenuItem { name: String::from("Es Teh Susu"), price: 5000 },
        MenuItem { name: String::from("Es Coklat"), price: 10000 },
        MenuItem { name: String::from("Es Cappucino"), price: 10000 },
        MenuItem { name: String::from("Es Cincau"), price: 5000 },
        MenuItem { name: String::from("Jus Apel"), price: 10000 },
    ];

    println!("{}", "=".repeat(40));
    println!("         PROGRAM KASIR SEDERHANA         ");
    println!("{}", "=".repeat(40));
    
    // Display menu makanan
    println!("          PILIH MENU MAKANAN            ");
    println!("{}", "=".repeat(40));
    println!("0. Tidak membeli makanan");
    for (i, item) in food_menu.iter().enumerate() {
        println!("{}. {} Rp {}", i + 1, item.name, item.price);
    }
    println!("{}", "=".repeat(40));

    // menu yang di pesan
    print!("Pilih makanan (0-5): ");
    io::stdout().flush().unwrap();
    let mut food_choice = String::new();
    io::stdin().read_line(&mut food_choice).unwrap();
    let food_idx: usize = food_choice.trim().parse::<usize>().unwrap_or(6); // Invalid index if parse fails
    
    let mut total_food = 0;
    let mut food_name = String::from("Tidak ada");
    let mut portions = 0;

    if food_idx > 0 && food_idx <= food_menu.len() {
        print!("Berapa porsi: ");
        io::stdout().flush().unwrap();
        let mut portions_input = String::new();
        io::stdin().read_line(&mut portions_input).unwrap();
        portions = portions_input.trim().parse().unwrap_or(0);
        
        total_food = food_menu[food_idx - 1].price * portions;
        food_name = food_menu[food_idx - 1].name.clone();
    }

    // Display menu minuman
    println!("\n          PILIH MENU MINUMAN            ");
    println!("{}", "=".repeat(40));
    println!("0. Tidak membeli minuman");
    for (i, item) in drink_menu.iter().enumerate() {
        println!("{}. {} Rp {}", i + 1, item.name, item.price);
    }
    println!("{}", "=".repeat(40));

    // pesan menu minuman
    print!("Pilih minuman (0-5): ");
    io::stdout().flush().unwrap();
    let mut drink_choice = String::new();
    io::stdin().read_line(&mut drink_choice).unwrap();
    let drink_idx: usize = drink_choice.trim().parse::<usize>().unwrap_or(6); // Invalid index if parse fails

    let mut total_drink = 0;
    let mut drink_name = String::from("Tidak ada");
    let mut glasses = 0;

    if drink_idx > 0 && drink_idx <= drink_menu.len() {
        print!("Berapa gelas: ");
        io::stdout().flush().unwrap();
        let mut glasses_input = String::new();
        io::stdin().read_line(&mut glasses_input).unwrap();
        glasses = glasses_input.trim().parse().unwrap_or(0);
        
        total_drink = drink_menu[drink_idx - 1].price * glasses;
        drink_name = drink_menu[drink_idx - 1].name.clone();
    }

    let total = total_food + total_drink;

    // Print hasil kuitansi pembelian
    println!("\n{}", "=".repeat(40));
    println!("           DAFTAR PEMBELIAN            ");
    println!("{}", "=".repeat(40));
    println!("Makanan      : {}", food_name);
    println!("Jumlah Porsi : {}", portions);
    println!("Minuman      : {}", drink_name);
    println!("Jumlah Gelas : {}", glasses);
    println!("{}", "=".repeat(40));
    println!("Total harga  : Rp {}", total);
    println!("{}", "=".repeat(40));
}