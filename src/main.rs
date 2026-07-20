use logos::{Lexer, Logos};
use std::io::{Write, stdin, stdout};
use std::process::{Child, Command, Stdio};

#[allow(dead_code)]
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
#[allow(dead_code)]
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
        let mut lex = ShellToken::lexer(input.as_str());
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
    },
    Pipeline{
        commands: Vec<Node<'a>>
    }
}


fn parse_shell_cmd<'a>(lex: &mut Lexer<'a, ShellToken<'a>>) -> Vec<Node<'a>> {
    let mut cmds = vec![];
    let mut current_exec = "";
    let mut current_args = Vec::new();
    while let Some(Ok(token)) = lex.next() {
        match token {
            ShellToken::Text(t) => if current_exec.is_empty() {
                current_exec = t;
            } else {
                current_args.push(t);
            }
            ShellToken::Pipe => {
                let cmd = Node::Command { exec: current_exec, args: std::mem::take(&mut current_args) };
                current_exec = "";
                if let Some(Node::Pipeline { commands }) = cmds.last_mut() {
                    commands.push(cmd);
                } else {
                    cmds.push(Node::Pipeline { commands: vec![cmd] });
                }
            }
            ShellToken::CmdEnd => if !current_exec.is_empty() {
                let cmd = Node::Command { exec: current_exec, args: std::mem::take(&mut current_args) };
                current_exec = "";
                if let Some(Node::Pipeline { commands }) = cmds.last_mut() {
                    commands.push(cmd);
                } else {
                    cmds.push(cmd);
                }
            }
            _=>todo!()
        }
    }
    cmds
}

fn execute_shell_cmd<'a>(root: Node<'a>) {
    match root {
        Node::Command { exec:_, args:_ } => {
            run_shell_cmd(&root, Stdio::inherit(), Stdio::inherit()).wait().expect("child process failed to exit!");
        }
        Node::Pipeline { commands } => {
            let cmd0 = run_shell_cmd(&commands[0], Stdio::inherit(), Stdio::piped()).stdout.expect("unable to open child's stdout!");
            let mut last_out = cmd0;
            for i in 1..commands.len()-1 {
                last_out = run_shell_cmd(&commands[i], Stdio::from(last_out), Stdio::piped()).stdout.expect("unable to open child's stdout!");
            }
            let cmdlen = commands.len();
            run_shell_cmd(&commands[cmdlen - 1], Stdio::from(last_out), Stdio::inherit()).wait().expect("child process failed to exit!");
        }
    }
}

fn run_shell_cmd<'a, T: Into<Stdio>, U: Into<Stdio>>(cmd: &Node<'a>, input: T, output: U) -> Child {
    match cmd {
        Node::Command { exec, args } => {
            Command::new(exec)
                .args(args)
                .stdin(input)
                .stdout(output)
                .spawn()
                .expect("command failed to start!")
        }
        _=>todo!()
    }
}
