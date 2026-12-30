use csvq::requote;

const CR: char = '\r';
const LF: char = '\n';

#[test]
fn crlf_round_trip_is_stable() {
    let input = format!("a,b{CR}{LF}1,2{CR}{LF}");
    let first = requote(&input).unwrap();
    let second = requote(&first).unwrap();
    assert_eq!(first, second);
    assert_eq!(first, format!("a,b{CR}{LF}1,2"));
}
