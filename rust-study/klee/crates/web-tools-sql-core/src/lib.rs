//! SQL 格式化与校验核心库。
//!
//! 校验基于 `sqlparser`（支持多方言、带行列位置的错误信息），
//! 格式化基于 `sqlformat`（sql-formatter-plus 的 Rust 移植）。

use sqlformat::{format, FormatOptions, Indent, QueryParams};
use sqlparser::ast::Statement;
use sqlparser::dialect::{
    AnsiDialect, GenericDialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect,
};
use sqlparser::parser::Parser;
use thiserror::Error;

/// 支持的 SQL 方言。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlDialect {
    /// 通用方言，无法识别的语法尽量宽松接受。
    Generic,
    /// ANSI SQL:2011。
    Ansi,
    MySql,
    PostgreSQL,
    SQLite,
}

impl SqlDialect {
    /// 从方言标识解析，WASM 边界使用。
    pub fn parse(value: &str) -> Result<Self, SqlToolsError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "generic" | "" => Ok(Self::Generic),
            "ansi" => Ok(Self::Ansi),
            "mysql" | "mariadb" => Ok(Self::MySql),
            "postgresql" | "postgres" | "pg" => Ok(Self::PostgreSQL),
            "sqlite" => Ok(Self::SQLite),
            other => Err(SqlToolsError::UnknownDialect(other.to_string())),
        }
    }

    fn parser(&self) -> Box<dyn sqlparser::dialect::Dialect> {
        match self {
            Self::Generic => Box::new(GenericDialect {}),
            Self::Ansi => Box::new(AnsiDialect {}),
            Self::MySql => Box::new(MySqlDialect {}),
            Self::PostgreSQL => Box::new(PostgreSqlDialect {}),
            Self::SQLite => Box::new(SQLiteDialect {}),
        }
    }
}

#[derive(Debug, Error)]
pub enum SqlToolsError {
    /// 语法错误，信息中包含 sqlparser 给出的行列位置。
    #[error("SQL syntax error: {0}")]
    Parse(String),
    #[error("unknown dialect: {0}")]
    UnknownDialect(String),
}

fn parse_statements(sql: &str, dialect: SqlDialect) -> Result<Vec<Statement>, SqlToolsError> {
    Parser::parse_sql(&*dialect.parser(), sql).map_err(|err| SqlToolsError::Parse(err.to_string()))
}

/// 校验 SQL 语法，成功时返回语句数量。
pub fn validate_sql(sql: &str, dialect: SqlDialect) -> Result<usize, SqlToolsError> {
    Ok(parse_statements(sql, dialect)?.len())
}

/// 格式化 SQL：先校验语法（错误带行列位置），再用 sqlformat 排版。
pub fn format_sql(
    sql: &str,
    dialect: SqlDialect,
    indent_spaces: usize,
    uppercase_keywords: bool,
) -> Result<String, SqlToolsError> {
    parse_statements(sql, dialect)?;
    let options = FormatOptions {
        indent: Indent::Spaces(indent_spaces.clamp(1, 32) as u8),
        uppercase: Some(uppercase_keywords),
        ..FormatOptions::default()
    };
    Ok(format(sql, &QueryParams::None, &options))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "select a,b from t where x=1";

    #[test]
    fn validate_returns_statement_count() {
        assert_eq!(validate_sql(SAMPLE, SqlDialect::Generic).unwrap(), 1);
        assert_eq!(
            validate_sql("select 1; select 2", SqlDialect::Generic).unwrap(),
            2
        );
    }

    #[test]
    fn validate_error_contains_position() {
        let err = validate_sql("selec * from t", SqlDialect::Generic).unwrap_err();
        assert!(err.to_string().contains("Line"), "unexpected: {err}");
    }

    #[test]
    fn format_uppercases_keywords_and_indents() {
        let out = format_sql(SAMPLE, SqlDialect::Generic, 2, true).unwrap();
        assert!(out.starts_with("SELECT"), "unexpected: {out}");
        assert!(out.contains("\nFROM\n"), "unexpected: {out}");
        assert!(out.contains("\nWHERE\n"), "unexpected: {out}");
        assert!(out.contains("\n  a,\n  b"), "unexpected: {out}");
    }

    #[test]
    fn format_multiple_statements() {
        let out = format_sql("select 1; select 2", SqlDialect::Generic, 2, true).unwrap();
        assert_eq!(out.matches("SELECT").count(), 2, "unexpected: {out}");
    }

    #[test]
    fn dialect_parse_is_case_insensitive() {
        assert_eq!(
            SqlDialect::parse("PostgreSQL").unwrap(),
            SqlDialect::PostgreSQL
        );
        assert!(SqlDialect::parse("oracle").is_err());
    }
}
