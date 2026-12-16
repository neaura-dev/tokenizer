include!("tokenizer.rs");

fn main() {
    let a = parse::tokenize("A B C");
    for i in a {
        println!("{}", i);
    }
}
