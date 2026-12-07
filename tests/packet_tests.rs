//! milestone 1 tests. work top to bottom: each exercise builds on the last.
//! run one at a time with e.g. `cargo test read_u8`.

use echo_dns::packet::{ByteReader, Header, Packet, ParseError, QueryType, Question};

/// a real query for `example.com`, type A, as `dig example.com` would send it.
const EXAMPLE_QUERY: &[u8] = &[
    // header
    0x12, 0x34, // id
    0x01, 0x00, // flags: recursion desired
    0x00, 0x01, // 1 question
    0x00, 0x00, // 0 answers
    0x00, 0x00, // 0 authority
    0x00, 0x00, // 0 additional
    // question: 7 example 3 com 0
    7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0,
    0x00, 0x01, // type A
    0x00, 0x01, // class IN
];

// --- exercise 1: read_u8 ---------------------------------------------------

#[test]
fn read_u8_moves_the_cursor() {
    let mut r = ByteReader::new(&[0xAB, 0xCD]);
    assert_eq!(r.read_u8(), Ok(0xAB));
    assert_eq!(r.pos(), 1);
    assert_eq!(r.read_u8(), Ok(0xCD));
}

#[test]
fn read_u8_past_the_end_errors() {
    let mut r = ByteReader::new(&[]);
    assert_eq!(r.read_u8(), Err(ParseError::UnexpectedEnd { needed: 1, at: 0 }));
}

// --- exercise 2: read_u16 --------------------------------------------------

#[test]
fn read_u16_is_big_endian() {
    let mut r = ByteReader::new(&[0x12, 0x34]);
    assert_eq!(r.read_u16(), Ok(0x1234));
    assert_eq!(r.pos(), 2);
}

#[test]
fn read_u16_with_one_byte_left_errors() {
    let mut r = ByteReader::new(&[0x01]);
    assert_eq!(r.read_u16(), Err(ParseError::UnexpectedEnd { needed: 2, at: 0 }));
}

// --- exercise 3: read_name -------------------------------------------------

#[test]
fn read_name_joins_labels_with_dots() {
    let mut r = ByteReader::new(&EXAMPLE_QUERY[12..]);
    assert_eq!(r.read_name().as_deref(), Ok("example.com"));
    assert_eq!(r.pos(), 13, "cursor should sit right after the zero byte");
}

#[test]
fn read_name_root_is_empty() {
    let mut r = ByteReader::new(&[0]);
    assert_eq!(r.read_name().as_deref(), Ok(""));
}

#[test]
fn read_name_rejects_reserved_label_lengths() {
    let mut r = ByteReader::new(&[0x40, b'x']);
    assert_eq!(r.read_name(), Err(ParseError::BadLabelLength(0x40)));
}

#[test]
fn read_name_truncated_label_errors() {
    let mut r = ByteReader::new(&[5, b'a', b'b']);
    assert!(matches!(r.read_name(), Err(ParseError::UnexpectedEnd { .. })));
}

// --- exercise 4: Header::parse ---------------------------------------------

#[test]
fn header_parses_all_six_fields() {
    let mut r = ByteReader::new(EXAMPLE_QUERY);
    let header = Header::parse(&mut r).unwrap();
    assert_eq!(
        header,
        Header {
            id: 0x1234,
            flags: 0x0100,
            question_count: 1,
            answer_count: 0,
            authority_count: 0,
            additional_count: 0,
        }
    );
    assert_eq!(r.pos(), 12);
}

// --- exercise 5: flag bits -------------------------------------------------

#[test]
fn header_flags_for_a_query() {
    let header = Header::parse(&mut ByteReader::new(EXAMPLE_QUERY)).unwrap();
    assert!(!header.is_response());
    assert!(header.recursion_desired());
}

#[test]
fn header_flags_for_a_response() {
    let mut bytes = EXAMPLE_QUERY.to_vec();
    bytes[2] = 0x80; // QR set, RD cleared
    let header = Header::parse(&mut ByteReader::new(&bytes)).unwrap();
    assert!(header.is_response());
    assert!(!header.recursion_desired());
}

// --- exercise 6: Question + Packet -----------------------------------------

#[test]
fn question_parses() {
    let mut r = ByteReader::new(&EXAMPLE_QUERY[12..]);
    let q = Question::parse(&mut r).unwrap();
    assert_eq!(q.name, "example.com");
    assert_eq!(q.qtype, QueryType::A);
    assert_eq!(q.qclass, 1);
}

#[test]
fn packet_parses_end_to_end() {
    let packet = Packet::parse(EXAMPLE_QUERY).unwrap();
    assert_eq!(packet.header.id, 0x1234);
    assert_eq!(packet.questions.len(), 1);
    assert_eq!(packet.questions[0].name, "example.com");
}

#[test]
fn truncated_packet_errors_instead_of_panicking() {
    for len in 0..EXAMPLE_QUERY.len() {
        let result = Packet::parse(&EXAMPLE_QUERY[..len]);
        assert!(result.is_err(), "a {len}-byte prefix should not parse");
    }
}

// --- exercise 7 (stretch): name compression --------------------------------
// remove the #[ignore] lines when you're ready.

#[test]
#[ignore = "exercise 7 (stretch): compression pointers"]
fn read_name_follows_a_compression_pointer() {
    // "example.com" at offset 0, then "www" + pointer back to offset 0.
    let bytes = [
        7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0, // 0..13
        3, b'w', b'w', b'w', 0xC0, 0x00, // 13..19
        0xAA, // something after the name
    ];
    let mut r = ByteReader::new(&bytes);
    assert_eq!(r.read_name().as_deref(), Ok("example.com"));
    assert_eq!(r.read_name().as_deref(), Ok("www.example.com"));
    assert_eq!(r.pos(), 19, "after a pointer the cursor continues past the 2 pointer bytes");
    assert_eq!(r.read_u8(), Ok(0xAA));
}

#[test]
#[ignore = "exercise 7 (stretch): compression pointers"]
fn read_name_detects_a_pointer_loop() {
    let bytes = [0xC0, 0x00]; // a pointer to itself
    let mut r = ByteReader::new(&bytes);
    assert_eq!(r.read_name(), Err(ParseError::PointerLoop));
}
