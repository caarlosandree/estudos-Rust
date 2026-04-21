fn main() {

    println!("Olá, mundo!");

    println!("Digite seu nome: ");
    let mut nome = String::new();
    std::io::stdin().read_line(&mut nome).unwrap();
    let nome = nome.trim();
    println!("Olá, {}!", nome);

    println!("{}, Digite um número: ", nome);
    let mut num = String::new();
    std::io::stdin().read_line(&mut num).unwrap();
    let num: i32 = num.trim().parse().unwrap();
    println!("{} digitou: {}", nome, num);

    println!("{}, Obrigado por participar!", nome);
}
