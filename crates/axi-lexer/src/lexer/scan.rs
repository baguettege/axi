use axi_syntax::Token;
use crate::lexer::stream::CharStream;
use crate::lexer::token;
use crate::{Error, Result};

pub(super) fn token(stream: &mut CharStream) -> Result<Token> {
    match stream.peek().ok_or(Error::UnexpectedEof)? {
        c if c.is_ascii_digit() => scan_numeric(stream),
        '\'' => scan_char(stream),
        '"' => scan_str(stream),
        c if c.is_ascii_alphabetic() || c == '_' => Ok(scan_ident(stream)),
        c => token::symbol(stream).ok_or(Error::UnexpectedChar(c))
    }
}

fn scan_numeric(stream: &mut CharStream) -> Result<Token> {
    let s = stream.scan(|stream| {
        // consume 1st half of the number
        stream.advance_while(|c| c.is_ascii_digit());

        if stream.peek() == Some('.')
            && stream.ahead(1).is_some_and(|c| c.is_ascii_digit())
        {
            // consume the `.`
            stream.advance();
            // consume 2nd half of the number
            stream.advance_while(|c| c.is_ascii_digit());
        }
    });

    let dots = s
        .chars()
        .filter(|&c| c == '.')
        .count();

    match dots {
        0 => s.parse::<i64>()
            .map(Token::Int)
            .map_err(|_| Error::InvalidInt(s.to_string())),
        1 => s.parse::<f64>()
            .map(Token::Float)
            .map_err(|_| Error::InvalidFloat(s.to_string())),
        _ => unreachable!(),
    }
}

fn scan_char(stream: &mut CharStream) -> Result<Token> {
    stream.expect('\'')?;
    let c = stream.advance().ok_or(Error::UnexpectedEof)?;
    stream.expect('\'')?;
    Ok(Token::Char(c))
}

fn scan_str(stream: &mut CharStream) -> Result<Token> {
    stream.expect('"')?;
    let s = stream.advance_while(|c| c != '"').to_string();
    stream.expect('"')?;
    Ok(Token::Str(s))
}

fn scan_ident(stream: &mut CharStream) -> Token {
    let s = stream.advance_while(
        |c| c.is_ascii_alphanumeric() || c == '_');
    token::keyword(s).unwrap_or_else(|| Token::Ident(s.to_string()))
}
