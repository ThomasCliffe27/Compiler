mod lexer;
mod tokens;

use lexer::Lexer;
use std::fs;
use tokens::Token;

fn main() {
    let source: String = fs::read_to_string("programs/test.c").expect("Failed to read source file");

    println!("{}", source);

    let mut lexer: Lexer = Lexer::new(&source);
    let tokens: Vec<Token> = match lexer.tokenise() {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("Lexer error: {e}");
            return;
        }
    };
    println!("{:?}", tokens);
}
