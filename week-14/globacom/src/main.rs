
use std::io;
use std::io::Read;




fn display(file_name: &str) {
    let mut file = std::fs::File::open(file_name).unwrap();




    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();




    println!("{}", contents);
}




fn main() {
    println!("Welcome to Globacom Database");
    println!("Select your role:");
    println!("1. Administrator");
    println!("2. Project Manager");
    println!("3. Employee");
    println!("4. Customer");
    println!("5. Vendor");




    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();




    let choice = input.trim().parse::<i32>().unwrap();




    match choice {
        1 => display("globacom_dbase.sql"),
        2 => display("project.sql"),
        3 => display("staff.sql"),
        4 => display("customer.sql"),
        5 => display("dataplan.sql"),
        _ => println!("Invalid selection"),
    }
}