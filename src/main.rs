use logos::{Lexer, Logos};
use std::io::{Write, stdin, stdout};
use std::process::Command;

#[derive(Debug, Logos, Clone)]
#[logos(skip r"[^\S\n]+")]
enum ShellToken<'a>{
    #[regex(r"[^\s|>&;<$\[]+", priority = 1)]
    Text(&'a str),
    #[token("|")]
    Pipe,
    #[token("|>")]
    TypedPipe,
    #[regex(r"\d?>", redirect_parse)]
    Redirect(u8),
    #[token("<")]
    Insert,
    #[regex(">>", redirect_parse)]
    Append(u8),
    #[regex(r"&\d", |lex| lex.slice()[1..].parse::<u8>().unwrap())]
    Fd(u8),
    #[regex(";|\n")]
    CmdEnd,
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
    print!("irish ~> ");
    stdout().flush().expect("Failed to flush stdout");
    while stdin().read_line(&mut input).expect("Failed to read stdin line!") != 0 {
        let mut lex = ShellToken::lexer(input.trim_end());
        let parsed = parse_shell_cmd(&mut lex);
        for cmd in parsed {
            execute_shell_cmd(cmd);
        }
        print!("irish ~> ");
        stdout().flush().expect("Failed to flush stdout");
        input.clear();
    }
    println!("Goodbye!");
}

#[derive(Debug)]
enum Node<'a> {
    Command{
        exec: &'a str,
        args: Vec<&'a str>,
    }
}

#[derive(Debug, PartialEq)]
enum ParseState {
    Arg0,
    Args
}

fn parse_shell_cmd<'a>(lex: &mut Lexer<'a, ShellToken<'a>>) -> Vec<Node<'a>> {
    let mut cmds = vec![Node::Command { exec: "", args: Vec::new() }];
    let mut state = vec![ParseState::Arg0];
    while let Some(Ok(token)) = lex.next() {
        match token {
            ShellToken::Text(t) => if state[state.len() - 1] == ParseState::Arg0 {
                state.pop();
                state.push(ParseState::Args);
                let cmd_size = cmds.len();
                let Node::Command { exec, args:_ } = &mut cmds[cmd_size - 1] else { unreachable!() };
                *exec = t;
            } else if state[state.len() - 1] == ParseState::Args {
                let cmd_size = cmds.len();
                let Node::Command{exec:_, args} = &mut cmds[cmd_size - 1] else { unreachable!() };
                args.push(t);
            }
            ShellToken::CmdEnd => {
                state.pop();
                state.push(ParseState::Arg0);
                cmds.push(Node::Command { exec: "", args: Vec::new() });
            }
            _=>todo!()
        }
    }
    cmds
}

fn execute_shell_cmd<'a>(root: Node<'a>) {
    match root {
        Node::Command { exec, args } => {
            let output = Command::new(exec)
                .args(args)
                .output()
                .expect("Failed to execute command!");
            print!("{}", std::string::String::from_utf8_lossy(&output.stdout));
        }
    }
}
