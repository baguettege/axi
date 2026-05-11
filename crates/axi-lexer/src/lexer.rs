use crate::lexer::stream::CharStream;
use crate::Result;
use axi_syntax::Token;

mod stream;
mod token;
mod scan;

pub fn lex(input: &str) -> Result<Vec<Token>> {
    let mut stream = CharStream::new(input);
    let mut tokens = Vec::new();

    while !stream.is_at_end() {
        skip_trivia(&mut stream);
        if stream.is_at_end() { break; }
        tokens.push(scan::token(&mut stream)?);
    }

    Ok(tokens)
}

fn skip_trivia(stream: &mut CharStream) {
    loop {
        stream.advance_while(char::is_whitespace);

        if stream.advance_if('#') {
            stream.advance_while(|c| c != '\n');
        } else {
            return;
        }
    }
}
