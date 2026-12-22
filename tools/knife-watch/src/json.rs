//! 只讀引擎寫的計畫和帳本,夠用就好;看不懂就報錯,不猜。
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum V {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<V>),
    Obj(BTreeMap<String, V>),
}

impl V {
    pub fn get(&self, k: &str) -> &V {
        match self {
            V::Obj(m) => m.get(k).unwrap_or(&V::Null),
            _ => &V::Null,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            V::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            V::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn strs(&self) -> Vec<String> {
        match self {
            V::Arr(a) => a
                .iter()
                .filter_map(|x| x.str().map(str::to_owned))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// 寫成 JSON 的字串。
pub fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            c if (c as u32) < 0x20 => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o + "\""
}

pub fn parse(t: &str) -> Result<V, String> {
    let mut p = P {
        b: t.as_bytes(),
        i: 0,
    };
    let v = p.value(0)?;
    p.ws();
    if p.i != p.b.len() {
        return Err(format!("後面還有東西,位置 {}", p.i));
    }
    Ok(v)
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn ws(&mut self) {
        while self.b.get(self.i).is_some_and(|c| b" \t\r\n".contains(c)) {
            self.i += 1;
        }
    }
    fn eat(&mut self, w: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(())
        } else {
            Err(format!("位置 {} 應該是 {w}", self.i))
        }
    }
    fn value(&mut self, depth: usize) -> Result<V, String> {
        if depth > 64 {
            return Err("太多層".into());
        }
        self.ws();
        match self.b.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut m = BTreeMap::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(V::Obj(m));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    self.eat(":")?;
                    let v = self.value(depth + 1)?;
                    if m.insert(k.clone(), v).is_some() {
                        return Err(format!("{k} 寫了兩次"));
                    }
                    self.ws();
                    if self.b.get(self.i) == Some(&b',') {
                        self.i += 1;
                        continue;
                    }
                    self.eat("}")?;
                    return Ok(V::Obj(m));
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(V::Arr(a));
                }
                loop {
                    a.push(self.value(depth + 1)?);
                    self.ws();
                    if self.b.get(self.i) == Some(&b',') {
                        self.i += 1;
                        continue;
                    }
                    self.eat("]")?;
                    return Ok(V::Arr(a));
                }
            }
            Some(b'"') => Ok(V::Str(self.string()?)),
            Some(b't') => self.eat("true").map(|()| V::Bool(true)),
            Some(b'f') => self.eat("false").map(|()| V::Bool(false)),
            Some(b'n') => self.eat("null").map(|()| V::Null),
            Some(_) => {
                let s = self.i;
                while self
                    .b
                    .get(self.i)
                    .is_some_and(|c| b"+-.eE0123456789".contains(c))
                {
                    self.i += 1;
                }
                std::str::from_utf8(&self.b[s..self.i])
                    .ok()
                    .and_then(|x| x.parse().ok())
                    .map(V::Num)
                    .ok_or(format!("位置 {s} 看不懂"))
            }
            None => Err("沒寫完".into()),
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let h = self.b.get(self.i..self.i + 4).ok_or("\\u 沒寫完")?;
        self.i += 4;
        std::str::from_utf8(h)
            .ok()
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or("\\u 看不懂".into())
    }
    fn string(&mut self) -> Result<String, String> {
        self.eat("\"")?;
        let mut o: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or("字串沒寫完")?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(o).map_err(|_| "不是 UTF-8".into()),
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("字串沒寫完")?;
                    self.i += 1;
                    let ch = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'"' | b'\\' | b'/' => e as char,
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) {
                                self.eat("\\u")?;
                                let l = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&l) {
                                    return Err("\\u 不成對".into());
                                }
                                u = 0x10000 + ((u - 0xD800) << 10) + (l - 0xDC00);
                            }
                            char::from_u32(u).ok_or("\\u 不是字")?
                        }
                        _ => return Err("跳脫字看不懂".into()),
                    };
                    let mut buf = [0u8; 4];
                    o.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
                _ => o.push(c),
            }
        }
    }
}
