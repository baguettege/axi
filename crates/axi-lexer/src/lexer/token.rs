use axi_syntax::Token;
use crate::lexer::stream::CharStream;

pub(super) fn keyword(s: &str) -> Option<Token> {
    Some(match s {
        "nil" => Token::Nil,
        "true" => Token::Bool(true),
        "false" => Token::Bool(false),

        "not" => Token::Not,
        "and" => Token::And,
        "or" => Token::Or,

        "fn" => Token::Fn,
        "module" => Token::Module,
        "struct" => Token::Struct,
        "import" => Token::Import,
        "as" => Token::As,

        "let" => Token::Let,

        "if" => Token::If,
        "else" => Token::Else,
        "switch" => Token::Switch,

        "while" => Token::While,
        "for" => Token::For,
        "in" => Token::In,

        "break" => Token::Break,
        "continue" => Token::Continue,

        "return" => Token::Return,
        "raise" => Token::Raise,

        "try" => Token::Try,
        "catch" => Token::Catch,
        "finally" => Token::Finally,

        _ => return None,
    })
}

pub(super) fn symbol(stream: &mut CharStream) -> Option<Token> {
    let (token, n) = match (stream.peek()?, stream.ahead(1)) {
        ('(', _) => (Token::LParen, 1),
        (')', _) => (Token::RParen, 1),
        ('{', _) => (Token::LBrace, 1),
        ('}', _) => (Token::RBrace, 1),
        ('[', _) => (Token::LBrack, 1),
        (']', _) => (Token::RBrack, 1),

        (',', _) => (Token::Comma, 1),
        (':', _) => (Token::Colon, 1),
        (';', _) => (Token::Semicolon, 1),
        ('.', _) => (Token::Dot, 1),
        ('=', Some('>')) => (Token::Arrow, 2),
        ('_', _) => (Token::Underscore, 1),

        ('*', _) => (Token::Star, 1),
        ('/', _) => (Token::Slash, 1),
        ('%', _) => (Token::Percent, 1),
        ('+', _) => (Token::Plus, 1),
        ('-', _) => (Token::Minus, 1),

        ('=', Some('=')) => (Token::EqEq, 2),
        ('=', _) => (Token::Assign, 1),

        ('!', Some('=')) => (Token::Ne, 2),

        ('<', Some('=')) => (Token::Le, 2),
        ('<', _) => (Token::Lt, 1),

        ('>', Some('=')) => (Token::Ge, 2),
        ('>', _) => (Token::Gt, 1),

        ('?', _) => (Token::Question, 1),

        _ => return None,
    };

    stream.advance_by(n);
    Some(token)
}
