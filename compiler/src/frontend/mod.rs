pub mod ast;

lalrpop_util::lalrpop_mod!(
    pub grammar,
    "/frontend/grammar.rs"
);

pub fn parse_statement(
    input: &str,
) -> Result<ast::Stmt, lalrpop_util::ParseError<usize, lalrpop_util::lexer::Token<'_>, &'static str>>
{
    grammar::StatementParser::new().parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn let_stmt() {
        assert!(parse_statement("let i32 x;").is_ok());
        assert!(parse_statement("let i32 x = 5;").is_ok());
        assert!(parse_statement("let i32 x=5;").is_ok());
        assert!(parse_statement("let x = 3;").is_err());
    }

    #[test]
    fn assign() {
        assert!(parse_statement("x = 3;").is_ok());
        assert!(parse_statement("x = 3 * x;").is_ok());
        assert!(parse_statement("x = 3 * x + 5;").is_ok());
        assert!(parse_statement("x = 3").is_err());
    }
}
