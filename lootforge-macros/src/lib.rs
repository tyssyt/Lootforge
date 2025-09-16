use std::iter;
use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn tooltip(input: TokenStream) -> TokenStream {
    let input_string = unwrap_string(input);
    let tokens = tokenize_string(input_string);
    wrap_tokens(tokens)
}

fn unwrap_string(input: TokenStream) -> String {
    let token_trees: Vec<_> = input.clone().into_iter().collect();
    if token_trees.len() != 1 {
        panic!("tooltip macro expect exactly one string argument");
    }
    match &token_trees[0] {
        TokenTree::Literal(literal) => literal.to_string(),
        _ => panic!("tooltip macro expect exactly one string argument"),
    }
}

#[derive(Debug)]
enum Token {
    Text(String),
    Roll,
    Range,
    Bleed,
    Fracture,
    Madness,
    Void,
}
impl Token {
    fn from(s: &str) -> Self {
        match s {
            ""         => Token::Text("%".to_owned()),
            "roll"     => Token::Roll,
            "range"    => Token::Range,
            "bleed"    => Token::Bleed,
            "fracture" => Token::Fracture,
            "madness"  => Token::Madness,
            "void"     => Token::Void,
            _ => panic!("unknown token: {}", s)
        }
    }
}

fn tokenize_string(input: String) -> Vec<Token> {
    let mut tokens = Vec::new();

    let mut s: &str = &input[1..input.len() - 1];
    while let Some((text, rest)) = s.split_once('%') {
        tokens.push(Token::Text(text.to_owned()));

        let token_end = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
        let (token, rest) = rest.split_at(token_end);
        tokens.push(Token::from(token));
        s = rest;
    }
    if s.len() > 0 {
        tokens.push(Token::Text(s.to_owned()));
    }
    tokens
}


fn wrap_tokens(tokens: Vec<Token>) -> TokenStream {
    let tokens = create_job()
        .chain(tokens.into_iter().flat_map(|t| translate_token(t).into_iter()))
        .chain(iter::once(ident("job")));

    group(Delimiter::Brace, tokens).into()
}

fn create_job() -> impl Iterator<Item=TokenTree> {
    [
        ident("let"),
        ident("mut"),
        ident("job"),
        punct('='),
        ident("text"),
        j_punct(':'),
        punct(':'),
        ident("LayoutJob"),
        group(Delimiter::Brace, [
            ident("wrap"),
            punct(':'),
            ident("text"),
            j_punct(':'),
            punct(':'),
            ident("TextWrapping"),
            group(Delimiter::Brace, [
                ident("max_rows"),
                punct(':'),
                usize_literal(1),
                punct(','),
                j_punct('.'),
                punct('.'),
            ].into_iter().chain(default())),
            punct(','),
            ident("break_on_newline"),
            punct(':'),
            ident("false"),
            punct(','),
            j_punct('.'),
            punct('.'),
        ].into_iter().chain(default())),
        punct(';'),
    ].into_iter()
}

fn translate_token(token: Token) -> Vec<TokenTree> {
    let mut statement: Vec<_> = match token {
        Token::Text(text) if text.len() > 0 =>
            add_job([string_literal(&text)]).collect(),
        Token::Text(_)  => return vec![],
        Token::Roll     => add_job(iter::once(punct('&')).chain(call("roll", "to_string", []))).collect(),
        Token::Range    => range().collect(),
        Token::Bleed    => add_job_color([string_literal("bleed")], element("Bleed")).collect(),
        Token::Fracture => add_job_color([string_literal("fracture")], element("Fracture")).collect(),
        Token::Madness  => add_job_color([string_literal("madness")], element("Madness")).collect(),
        Token::Void     => add_job_color([string_literal("void")], element("Void")).collect(),
    };
    statement.push(punct(';'));
    statement
}

fn range() -> impl Iterator<Item = TokenTree> {
    fn rr(fun: &str) -> impl Iterator<Item=TokenTree> {
        [
            ident("this"),
            punct('.'),
        ].into_iter()
        .chain(call("roll_range", fun, []))
        .chain(iter::once(punct(',')))
    }

    add_job_color(
        [
            punct('&'),
            ident("format"),
            punct('!'),
            group(Delimiter::Parenthesis,
                [
                    string_literal("({}-{})"),
                    punct(','),
                ].into_iter()
                    .chain(rr("start"))
                    .chain(rr("end"))
            ),
        ],
        [ident("Color32"), j_punct(':'), punct(':'), ident("GRAY")],
    )
}

fn add_job(text: impl IntoIterator<Item=TokenTree>) -> impl Iterator<Item = TokenTree> {
        call("job", "add",
        text.into_iter()
        .chain([
            punct(','),
            ident("None"),
        ])
    )
}
fn add_job_color(text: impl IntoIterator<Item=TokenTree>, color: impl IntoIterator<Item=TokenTree>) -> impl Iterator<Item = TokenTree> {
    call("job", "add",
        text.into_iter()
        .chain([
            punct(','),
            ident("Some"),
            group(Delimiter::Parenthesis, color),
        ])
    )
}

fn element(name: &str) -> impl Iterator<Item = TokenTree> {
    [
        ident("Element"),
        j_punct(':'),
        punct(':'),
        ident(name),
        punct('.'),
        ident("color"),
        group(Delimiter::Parenthesis, []),
    ].into_iter()
}

fn default() -> impl Iterator<Item = TokenTree> {
    [
        ident("Default"),
        j_punct(':'),
        punct(':'),
        ident("default"),
        group(Delimiter::Parenthesis, []),
    ].into_iter()
}

fn call(obj: &str, fun: &str, args: impl IntoIterator<Item=TokenTree>) -> impl Iterator<Item = TokenTree> {
    [
        ident(obj),
        punct('.'),
        ident(fun),
        group(Delimiter::Parenthesis, args),
    ].into_iter()
}

fn group(delimiter: Delimiter, elements: impl IntoIterator<Item=TokenTree>) -> TokenTree {
    Group::new(delimiter, elements.into_iter().collect()).into()
}

fn ident(string: &str) -> TokenTree {
    Ident::new(string, Span::call_site()).into()
}

fn punct(ch: char) -> TokenTree {
    Punct::new(ch, Spacing::Alone).into()
}

fn j_punct(ch: char) -> TokenTree {
    Punct::new(ch, Spacing::Joint).into()
}

fn string_literal(string: &str) -> TokenTree {
    Literal::string(string).into()
}

fn usize_literal(u: usize) -> TokenTree {
    Literal::usize_unsuffixed(u).into()
}