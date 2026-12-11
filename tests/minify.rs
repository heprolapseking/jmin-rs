use jmin::tokenizer::{scan, TokenKind};
use jmin::{minify, minify_bytes};

#[test]
fn strips_insignificant_whitespace() {
    let source = "{\n  \"a\": 1,\n  \"b\": [1, 2]\n}\n";
    assert_eq!(minify(source).unwrap(), "{\"a\":1,\"b\":[1,2]}");
}

#[test]
fn preserves_key_order() {
    let source = "{\"z\": 1, \"a\": 2, \"m\": 3}";
    assert_eq!(minify(source).unwrap(), "{\"z\":1,\"a\":2,\"m\":3}");
}

#[test]
fn keeps_duplicate_keys() {
    let source = "{\"id\": 1, \"id\": 2}";
    assert_eq!(minify(source).unwrap(), "{\"id\":1,\"id\":2}");
}

#[test]
fn keeps_number_spelling() {
    let source = "[1.50, 1e3, -0.25]";
    assert_eq!(minify(source).unwrap(), "[1.50,1e3,-0.25]");
}

#[test]
fn leaves_string_contents_alone() {
    let source = "{ \"note\": \"a  b \\n \\\"q\\\" \\u00e9\" }";
    let expected = "{\"note\":\"a  b \\n \\\"q\\\" \\u00e9\"}";
    assert_eq!(minify(source).unwrap(), expected);
}

#[test]
fn rejects_unterminated_string() {
    assert!(minify("{\"a\": \"oops}").is_err());
}

#[test]
fn rejects_unbalanced_containers() {
    assert!(minify("[1, 2").is_err());
}

#[test]
fn counts_tokens_in_nested_document() {
    let tokens = scan(b"{\"a\": [true, false, null]}").unwrap();
    assert_eq!(tokens.len(), 11);
    assert_eq!(tokens[0].kind, TokenKind::ObjectOpen);
}

#[test]
fn minify_bytes_matches_minify() {
    let source = " { \"k\" : [ 1 , 2 ] } ";
    assert_eq!(minify_bytes(source.as_bytes()).unwrap(), b"{\"k\":[1,2]}".to_vec());
}
