use compiler::ast::Program;
use compiler::lexer::Lexer;
use compiler::parser::Parser;
use compiler::tokens::Token;
// use compiler::codegen::CodeGen;
use std::fs;

fn main() {
    let path: &str = "programs/test.c";
    let source: String = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("Failed to read source file");
            return;
        }
    };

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

    let mut parser: Parser = Parser::new(tokens);
    let program: Program = match parser.parse() {
        Ok(program) => program,
        Err(e) => {
            eprint!("Parser error: {e}");
            return;
        }
    };

    println!("{:#?}", program);

    /*
    let mut code_gen: CodeGen = CodeGen::new();
    match code_gen.generate_program(&program) {
        Ok(_) => (),
        Err(e) => {
            eprint!("Code generation error: {e}");
            return;
        }
    };
    let assembly: String = code_gen.get_assembly();
    println!("{assembly}");
    */
}
