pub struct Reader {
    data: Vec<u8>,
}

impl Reader {
    pub fn map(path: &str) -> Result<Reader, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        Ok(Reader { data })
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn scan_fast(&self) -> i32 {
        for b in &self.data {
            if *b == 0 {
                break;
            }
        }
        0
    }

    pub fn scan_safe(&self) -> i32 {
        self.scan_fast()
    }
}
