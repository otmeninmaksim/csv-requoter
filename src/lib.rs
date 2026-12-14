use std::fmt;

const CR: char = '\r';
const LF: char = '\n';
const QUOTE: char = '"';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvError {
    pub line: usize,
    pub message: String,
}

impl CsvError {
    fn new(line: usize, message: &str) -> Self {
        Self { line, message: message.to_string() }
    }
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for CsvError {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    FieldStart,
    Unquoted,
    Quoted,
    AfterQuote,
}

pub fn requote(input: &str) -> Result<String, CsvError> {
    let records = parse(input)?;
    Ok(format_records(&records))
}

pub fn parse(input: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let mut chars = input.chars().peekable();
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut state = State::FieldStart;
    let mut line = 1usize;

    while let Some(ch) = chars.next() {
        match state {
            State::FieldStart => match ch {
                QUOTE => state = State::Quoted,
                ',' => record.push(String::new()),
                CR => {
                    if chars.peek() == Some(&LF) { chars.next(); }
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    line += 1;
                }
                LF => {
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    line += 1;
                }
                _ => {
                    field.push(ch);
                    state = State::Unquoted;
                }
            },
            State::Unquoted => match ch {
                ',' => {
                    record.push(field.clone());
                    field.clear();
                    state = State::FieldStart;
                }
                CR => {
                    if chars.peek() == Some(&LF) { chars.next(); }
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    state = State::FieldStart;
                    line += 1;
                }
                LF => {
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    state = State::FieldStart;
                    line += 1;
                }
                QUOTE => return Err(CsvError::new(line, "quote inside unquoted field")),
                _ => field.push(ch),
            },
            State::Quoted => match ch {
                QUOTE => {
                    if chars.peek() == Some(&QUOTE) {
                        chars.next();
                        field.push(QUOTE);
                    } else {
                        state = State::AfterQuote;
                    }
                }
                CR => {
                    if chars.peek() == Some(&LF) {
                        chars.next();
                    }
                    field.push(CR);
                    field.push(LF);
                    line += 1;
                }
                LF => {
                    field.push(LF);
                    line += 1;
                }
                _ => field.push(ch),
            },
            State::AfterQuote => match ch {
                ',' => {
                    record.push(field.clone());
                    field.clear();
                    state = State::FieldStart;
                }
                CR => {
                    if chars.peek() == Some(&LF) { chars.next(); }
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    state = State::FieldStart;
                    line += 1;
                }
                LF => {
                    record.push(field.clone());
                    field.clear();
                    records.push(record.clone());
                    record.clear();
                    state = State::FieldStart;
                    line += 1;
                }
                _ => return Err(CsvError::new(line, "unexpected character after closing quote")),
            },
        }
    }

    if state == State::Quoted {
        return Err(CsvError::new(line, "unclosed quoted field"));
    }

    if state == State::AfterQuote || state == State::Unquoted || !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }

    Ok(records)
}

pub fn format_records(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (index, record) in records.iter().enumerate() {
        for (field_index, field) in record.iter().enumerate() {
            if field_index > 0 { out.push(','); }
            format_field(field, &mut out);
        }
        if index + 1 < records.len() {
            out.push(CR);
            out.push(LF);
        }
    }
    out
}

fn format_field(field: &str, out: &mut String) {
    let needs_quotes = field.contains(',')
        || field.contains(QUOTE)
        || field.contains(LF)
        || field.contains(CR);
    if !needs_quotes {
        out.push_str(field);
        return;
    }
    out.push(QUOTE);
    for ch in field.chars() {
        if ch == QUOTE { out.push(QUOTE); }
        out.push(ch);
    }
    out.push(QUOTE);
}
