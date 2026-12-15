//! JSON mínimo (parser recursivo + serialização com escapes), só stdlib.
//! Suficiente para manifestos de renomeação e respostas da API.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn como_lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn como_objeto(&self) -> Option<&BTreeMap<String, Valor>> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
    pub fn como_bool(&self) -> Option<bool> {
        match self {
            Valor::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn como_numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        self.como_objeto().and_then(|o| o.get(nome))
    }
}

/// Escapa uma string como literal JSON (com aspas).
pub fn texto(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    saida.push('"');
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

pub fn serializar(v: &Valor) -> String {
    match v {
        Valor::Nulo => "null".to_string(),
        Valor::Bool(b) => b.to_string(),
        Valor::Numero(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Valor::Texto(s) => texto(s),
        Valor::Lista(l) => format!(
            "[{}]",
            l.iter().map(serializar).collect::<Vec<_>>().join(",")
        ),
        Valor::Objeto(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}:{}", texto(k), serializar(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Option<u8> {
        self.espacos();
        self.bytes.get(self.pos).copied()
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava {:?} na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut saida = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("string não terminada")?;
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(saida);
                }
                b'\\' => {
                    self.pos += 1;
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000C}'),
                        b'u' => {
                            let hex = |p: &Parser| -> Result<u32, String> {
                                let trecho = p
                                    .bytes
                                    .get(p.pos..p.pos + 4)
                                    .ok_or("\\u incompleto")?;
                                u32::from_str_radix(
                                    std::str::from_utf8(trecho).map_err(|_| "\\u inválido")?,
                                    16,
                                )
                                .map_err(|_| "\\u inválido".to_string())
                            };
                            let mut codigo = hex(self)?;
                            self.pos += 4;
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes[self.pos..].starts_with(b"\\u")
                            {
                                self.pos += 2;
                                let baixo = hex(self)?;
                                self.pos += 4;
                                codigo =
                                    0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                            }
                            saida.push(char::from_u32(codigo).unwrap_or('�'));
                        }
                        _ => return Err("escape inválido".to_string()),
                    }
                }
                _ => {
                    // copia o caractere UTF-8 inteiro
                    let resto = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "UTF-8 inválido")?;
                    let c = resto.chars().next().ok_or("fim inesperado")?;
                    saida.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido")?;
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar().ok_or("fim inesperado do JSON")? {
            b'{' => {
                self.pos += 1;
                let mut obj = BTreeMap::new();
                if self.espiar() == Some(b'}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(obj));
                }
                loop {
                    let chave = self.string()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    obj.insert(chave, v);
                    match self.espiar() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(obj));
                        }
                        _ => return Err(format!("esperava , ou }} na posição {}", self.pos)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut lista = Vec::new();
                if self.espiar() == Some(b']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.valor()?);
                    match self.espiar() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        _ => return Err(format!("esperava , ou ] na posição {}", self.pos)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.string()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
}

pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        bytes: entrada.as_bytes(),
        pos: 0,
    };
    let v = p.valor()?;
    if p.espiar().is_some() {
        return Err(format!("lixo depois do JSON na posição {}", p.pos));
    }
    Ok(v)
}
