use std::io::Read;

use harper_core::linting::{LintGroup, Linter as _};
use harper_core::spell::FstDictionary;
use harper_core::{Dialect, Document};
use serde::Serialize;

#[derive(Serialize)]
struct OutputLint {
    message: String,
    kind: String,
    problem_text: String,
    suggestions: Vec<String>,
    start: usize,
    end: usize,
}

#[derive(Serialize)]
struct Output {
    lints: Vec<OutputLint>,
    count: usize,
}

fn suggestion_text(suggestion: &harper_core::linting::Suggestion) -> String {
    match suggestion {
        harper_core::linting::Suggestion::ReplaceWith(chars) => chars.iter().collect(),
        harper_core::linting::Suggestion::InsertAfter(chars) => chars.iter().collect(),
        harper_core::linting::Suggestion::Remove => String::new(),
    }
}

fn main() {
    let mut dialect = Dialect::American;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--dialect" {
            if let Some(value) = args.next() {
                dialect = match value.to_lowercase().as_str() {
                    "british" => Dialect::British,
                    "australian" => Dialect::Australian,
                    "canadian" => Dialect::Canadian,
                    "indian" => Dialect::Indian,
                    _ => Dialect::American,
                };
            }
        }
    }

    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        eprintln!("harper-wasi-scan: cannot read stdin");
        std::process::exit(1);
    }

    let dictionary = FstDictionary::curated();
    let mut lint_group = LintGroup::new_curated(dictionary.clone(), dialect);
    let document = Document::new_plain_english(&text, &*dictionary);
    let source: Vec<char> = text.chars().collect();
    let lints = lint_group.lint(&document);

    let output_lints: Vec<OutputLint> = lints
        .into_iter()
        .map(|lint| {
            let mut suggestions: Vec<String> = Vec::new();
            for suggestion in &lint.suggestions {
                let text = suggestion_text(suggestion).trim().to_string();
                if !suggestions
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&text))
                {
                    suggestions.push(text);
                }
            }
            OutputLint {
                message: lint.message.clone(),
                kind: lint.lint_kind.to_string(),
                problem_text: lint.get_str(&source),
                suggestions,
                start: lint.span.start,
                end: lint.span.end,
            }
        })
        .collect();

    let output = Output {
        count: output_lints.len(),
        lints: output_lints,
    };
    match serde_json::to_string(&output) {
        Ok(json) => println!("{json}"),
        Err(error) => {
            eprintln!("harper-wasi-scan: cannot serialize result: {error}");
            std::process::exit(1);
        }
    }
}
