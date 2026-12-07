//! milestone 1: turn raw bytes into a dns packet.
//!
//! the wire format is in rfc 1035, section 4.1 (https://www.rfc-editor.org/rfc/rfc1035#section-4.1).
//! every number on the wire is big-endian ("network byte order").
//!
//! your job: replace every `todo!()` until `cargo test` is green.
//! the README has a hint for each one.

// the todo!() stubs don't use their arguments yet. delete this line when they're all gone.
#![allow(unused_variables, dead_code)]

use std::fmt;

// ---------------------------------------------------------------------------
// errors (given): parsing untrusted bytes must fail loudly, never panic.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// tried to read `needed` bytes at offset `at`, but the buffer ended.
    UnexpectedEnd { needed: usize, at: usize },
    /// a label length byte in 64..=191 is reserved / invalid.
    BadLabelLength(u8),
    /// compression pointers that point back at themselves forever.
    PointerLoop,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedEnd { needed, at } => {
                write!(f, "packet ended early: needed {needed} byte(s) at offset {at}")
            }
            ParseError::BadLabelLength(len) => write!(f, "invalid label length byte {len:#04x}"),
            ParseError::PointerLoop => write!(f, "name compression pointers form a loop"),
        }
    }
}

impl std::error::Error for ParseError {}

// ---------------------------------------------------------------------------
// byte reader: a cursor over a borrowed slice. note the lifetime `'a`:
// the reader borrows the packet bytes, it never copies or owns them.
// ---------------------------------------------------------------------------

pub struct ByteReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    /// where the cursor is right now.
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// exercise 1: read one byte and move the cursor forward.
    /// out of bytes? return `ParseError::UnexpectedEnd`.
    pub fn read_u8(&mut self) -> Result<u8, ParseError> {
        todo!("exercise 1: read_u8")
    }

    /// exercise 2: read two bytes as a big-endian u16.
    pub fn read_u16(&mut self) -> Result<u16, ParseError> {
        todo!("exercise 2: read_u16")
    }

    /// exercise 3: read a domain name like `example.com`.
    ///
    /// on the wire it is a list of labels, each prefixed by its length,
    /// ending with a zero byte: `7 example 3 com 0`.
    /// the root name (just `0`) becomes an empty string.
    ///
    /// stretch (exercise 7, ignored tests): a length byte starting with
    /// bits `11` is a compression pointer to an earlier offset.
    pub fn read_name(&mut self) -> Result<String, ParseError> {
        todo!("exercise 3: read_name")
    }
}

// ---------------------------------------------------------------------------
// header: the fixed 12 bytes at the start of every message.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub id: u16,
    pub flags: u16,
    pub question_count: u16,
    pub answer_count: u16,
    pub authority_count: u16,
    pub additional_count: u16,
}

impl Header {
    /// exercise 4: read the six u16 fields, in order.
    pub fn parse(reader: &mut ByteReader<'_>) -> Result<Self, ParseError> {
        todo!("exercise 4: Header::parse")
    }

    /// exercise 5a: the QR bit (the highest bit of `flags`). set = response.
    pub fn is_response(&self) -> bool {
        todo!("exercise 5a: is_response")
    }

    /// exercise 5b: the RD bit ("recursion desired"), bit 8 of `flags`.
    pub fn recursion_desired(&self) -> bool {
        todo!("exercise 5b: recursion_desired")
    }
}

// ---------------------------------------------------------------------------
// query type (given): an example of an enum that carries data.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    A,
    Aaaa,
    Cname,
    Unknown(u16),
}

impl From<u16> for QueryType {
    fn from(value: u16) -> Self {
        match value {
            1 => QueryType::A,
            5 => QueryType::Cname,
            28 => QueryType::Aaaa,
            other => QueryType::Unknown(other),
        }
    }
}

// ---------------------------------------------------------------------------
// question: what the client is asking for.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    pub qtype: QueryType,
    pub qclass: u16,
}

impl Question {
    /// exercise 6a: a name, then a u16 type, then a u16 class.
    pub fn parse(reader: &mut ByteReader<'_>) -> Result<Self, ParseError> {
        todo!("exercise 6a: Question::parse")
    }
}

// ---------------------------------------------------------------------------
// packet: header + questions. answers come in milestone 2.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub header: Header,
    pub questions: Vec<Question>,
}

impl Packet {
    /// exercise 6b: parse the header, then `question_count` questions.
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        todo!("exercise 6b: Packet::parse")
    }
}
