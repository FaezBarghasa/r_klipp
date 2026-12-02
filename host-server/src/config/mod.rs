//! Configuration engine with case-sensitive INI parsing and Jinja2 templating.

pub mod jinja;
pub mod parser;

pub use jinja::TemplateEngine;
pub use parser::{IniConfig, parse_case_sensitive_ini};
