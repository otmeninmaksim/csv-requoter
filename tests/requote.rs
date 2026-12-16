use csvq::{format_records, parse, requote};

const CR: char = '\r';
const LF: char = '\n';

fn crlf() -> String {
    format!("{CR}{LF}")
}

fn join_crlf(parts: &[&str]) -> String {
    parts.join(&crlf())
}

#[test]
fn quotes_plain_fields_only_when_needed() {
    let input = r#"name,city
ada,london
"#;
    let output = requote(input).unwrap();
    assert_eq!(output, format!("name,city{}{}ada,london", CR, LF));
}

#[test]
fn preserves_embedded_commas_and_quotes() {
    let input = r#"id,note
1,"hello, world"
2,"say ""hi"""
"#;
    let output = requote(input).unwrap();
    let expected = join_crlf(&[
        r#"id,note"#,
        r#"1,"hello, world""#,
        r#"2,"say ""hi""""#,
    ]);
    assert_eq!(output, expected);
}

#[test]
fn keeps_newlines_inside_quoted_fields() {
    let input = r#"id,body
1,"line one
line two"
"#;
    let records = parse(input).unwrap();
    assert_eq!(records[1][1], format!("line one{LF}line two"));
    let expected = join_crlf(&[
        r#"id,body"#,
        r#"1,"line one
line two""#,
    ]);
    assert_eq!(requote(input).unwrap(), expected);
}

#[test]
fn accepts_crlf_and_trailing_comma() {
    let input = format!("a,b,{CR}{LF}1,2,3{CR}{LF}");
    let records = parse(&input).unwrap();
    assert_eq!(records[0], vec!["a", "b", ""]);
    assert_eq!(records[1], vec!["1", "2", "3"]);
    assert_eq!(format_records(&records), format!("a,b,{CR}{LF}1,2,3"));
}

#[test]
fn rejects_unclosed_quote() {
    let err = parse(r#"id,note
1,"open
"#).unwrap_err();
    assert!(err.to_string().contains("unclosed quoted field"));
}
