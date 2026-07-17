use logos::{Lexer, Logos};
use std::io::stdin;

#[derive(Debug, Logos, Clone)]
#[logos(skip r"\s+")]
enum ShellToken<'a>{
    #[regex(r"[^\s&\[]+", priority = 1)]
    Text(&'a str),
    #[token("|")]
    Pipe,
    #[regex(r"\d?>", redirect_parse)]
    Redirect(u8),
    #[regex(">>", redirect_parse)]
    Append(u8),
    #[regex(r"&\d", |lex| lex.slice().strip_prefix("&").expect("File descriptor contained no &! (This error should not occur)").parse::<u8>().expect("File descriptor was not a parsable ASCII integer! (This error should not occur)"))]
    Fd(u8),
    #[token("[", code_block_callback)]
    CodeBlock(Vec<CodeToken<'a>>)
}

fn redirect_parse<'a>(lex: &mut Lexer<'a, ShellToken<'a>>) -> u8 {
    lex.slice()[0..1].parse::<u8>().unwrap_or(1)
}

#[derive(Debug, Logos, Clone)]
#[logos( skip r"\s+")]
enum CodeToken<'a>{
    #[regex(r"-|\+|\*|/")]
    Op(&'a str),
    #[regex(r#"".*?""#, |lex| &lex.slice()[1..lex.slice().len()-1])]
    String(&'a str),
    #[regex(r"\d+")]
    Int,
    #[regex(r"\d*\.\d+")]
    Float,
    #[regex(r"[a-zA-Z_][a-zA-Z_0-9]*")]
    Id,
    #[token("]")]
    EndBlock
}

fn code_block_callback<'a>(lex: &mut Lexer<'a, ShellToken<'a>>) -> Option<Vec<CodeToken<'a>>> {
    let mut code_lexer = lex.clone().morph::<CodeToken<'a>>();
    let mut tokens = Vec::new();
    while let Some(token) = code_lexer.next() {
        match token {
            Ok(CodeToken::EndBlock) => break,
            Err(_) => return None,
            Ok(tok) => tokens.push(tok),
        }
    }
    *lex = code_lexer.morph();
    Some(tokens)
}

fn main() {
    let mut input = String::new();
    while stdin().read_line(&mut input).expect("Failed to read stdin line!") != 0 {
        let lex = ShellToken::lexer(input.as_str());
        for tok in lex {
            match tok {
                Ok(t) => print!("{t:?} "),
                Err(_) => print!("ERROR")
            }
        }
        println!();
        input.clear();
    }
}
