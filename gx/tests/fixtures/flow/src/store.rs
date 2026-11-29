pub struct Store {
    pub keys: Vec<String>,
}

pub trait Backend {
    fn open(path: &str) -> Self;
}

impl Backend for Store {
    fn open(path: &str) -> Self {
        log("open");
        Store {
            keys: vec![path.to_string()],
        }
    }
}

pub struct Null;

impl Backend for Null {
    fn open(_path: &str) -> Self {
        Null
    }
}

impl Store {
    pub fn load_all(&mut self) -> usize {
        let mut n = 0;
        for key in self.keys.clone() {
            n += load(self, &key);
        }
        n
    }
}

pub fn load(store: &mut Store, key: &str) -> usize {
    if key.is_empty() {
        log("load: empty key");
        return 0;
    }
    store.keys.push(key.to_string());
    1
}

fn log(_msg: &str) {}
