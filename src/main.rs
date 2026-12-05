use compiler::lexer::Lexer;
use compiler::parser::Parser;
use compiler::tokens::Token;
use compiler::ast::Program;
use std::fs;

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

    let mut parser = Parser::new(tokens);
    let program: Program = match parser.parse() {
        Ok(program) => program,
        Err(e) => {
            eprint!("Parser error: {e}");
            return;
        }
    };

    println!("{:#?}", program);

}
