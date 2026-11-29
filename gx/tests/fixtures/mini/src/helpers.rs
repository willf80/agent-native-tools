use crate::Reader;

pub fn sample() -> Reader {
    Reader::map("sample.txt").unwrap()
}
