//! Núcleo do ARA 655 Renomeador em Massa.
//!
//! Regras de renomeação (padrão com {nome}/{n}/{data}/{ext}, prefixo,
//! sufixo, caixa, remoção de acentos, trocas de texto, sequência),
//! prévia com detecção de conflitos/colisões e manifesto para
//! desfazer. A prévia e a demo NUNCA tocam arquivos reais; renomear
//! de verdade só na pasta indicada, com --aplicar, em duas fases
//! (nomes temporários) para ciclos não se atropelarem.

use crate::json::{self, Valor};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const VERSAO: &str = "1.0.0";
pub const DATA_REFERENCIA: &str = "2026-12-15";

#[derive(Debug, Clone, PartialEq)]
pub struct Regras {
    /// Modelo do nome-base: {nome} {n} {data} {ext}. Vazio = {nome}.
    pub padrao: String,
    pub prefixo: String,
    pub sufixo: String,
    /// manter | minusculas | maiusculas | titulo
    pub caixa: String,
    pub remover_acentos: bool,
    /// pares (de, para) aplicados em ordem
    pub trocar: Vec<(String, String)>,
    pub sequencia_inicio: u64,
    pub sequencia_largura: usize,
    /// data fixa para {data} (AAAA-MM-DD); vazia = DATA_REFERENCIA
    pub data: String,
}

impl Default for Regras {
    fn default() -> Self {
        Regras {
            padrao: String::new(),
            prefixo: String::new(),
            sufixo: String::new(),
            caixa: "manter".to_string(),
            remover_acentos: false,
            trocar: Vec::new(),
            sequencia_inicio: 1,
            sequencia_largura: 3,
            data: String::new(),
        }
    }
}

impl Regras {
    pub fn de_json(v: &Valor) -> Result<Regras, String> {
        let mut r = Regras::default();
        let Some(obj) = v.como_objeto() else {
            return Ok(r);
        };
        let texto = |nome: &str| -> Option<String> {
            obj.get(nome).and_then(|x| x.como_texto()).map(str::to_string)
        };
        if let Some(x) = texto("padrao") {
            r.padrao = x;
        }
        if let Some(x) = texto("prefixo") {
            r.prefixo = x;
        }
        if let Some(x) = texto("sufixo") {
            r.sufixo = x;
        }
        if let Some(x) = texto("caixa") {
            if !["manter", "minusculas", "maiusculas", "titulo"].contains(&x.as_str()) {
                return Err(format!(
                    "caixa desconhecida {x:?} (use manter, minusculas, maiusculas, titulo)"
                ));
            }
            r.caixa = x;
        }
        if let Some(x) = obj.get("remover_acentos").and_then(|x| x.como_bool()) {
            r.remover_acentos = x;
        }
        if let Some(lista) = obj.get("trocar").and_then(|x| x.como_lista()) {
            for par in lista {
                match par {
                    Valor::Lista(p) if p.len() == 2 => {
                        let de = p[0].como_texto().unwrap_or_default().to_string();
                        let para = p[1].como_texto().unwrap_or_default().to_string();
                        if !de.is_empty() {
                            r.trocar.push((de, para));
                        }
                    }
                    Valor::Objeto(o) => {
                        let de = o
                            .get("de")
                            .and_then(|x| x.como_texto())
                            .unwrap_or_default()
                            .to_string();
                        let para = o
                            .get("para")
                            .and_then(|x| x.como_texto())
                            .unwrap_or_default()
                            .to_string();
                        if !de.is_empty() {
                            r.trocar.push((de, para));
                        }
                    }
                    _ => return Err("trocar precisa de pares [de, para]".to_string()),
                }
            }
        }
        if let Some(n) = obj.get("sequencia_inicio").and_then(|x| x.como_numero()) {
            r.sequencia_inicio = n.max(0.0) as u64;
        }
        if let Some(n) = obj.get("sequencia_largura").and_then(|x| x.como_numero()) {
            r.sequencia_largura = (n.max(1.0) as usize).min(10);
        }
        if let Some(x) = texto("data") {
            r.data = x;
        }
        Ok(r)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub original: String,
    pub novo: String,
    pub mudou: bool,
    pub conflito: Option<String>,
}

pub fn remover_acentos(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            'ñ' => 'n',
            'Ñ' => 'N',
            outro => outro,
        })
        .collect()
}

fn aplicar_caixa(s: &str, caixa: &str) -> String {
    match caixa {
        "minusculas" => s.to_lowercase(),
        "maiusculas" => s.to_uppercase(),
        "titulo" => s
            .split(' ')
            .map(|palavra| {
                let mut chars = palavra.chars();
                match chars.next() {
                    Some(primeira) => {
                        primeira.to_uppercase().collect::<String>()
                            + &chars.as_str().to_lowercase()
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
        _ => s.to_string(),
    }
}

/// Remove caracteres inválidos em nomes de arquivo e aparas perigosas.
pub fn sanitizar(nome: &str) -> String {
    let limpo: String = nome
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if (c as u32) < 0x20 => '-',
            c => c,
        })
        .collect();
    limpo.trim().trim_end_matches(['.', ' ']).to_string()
}

fn separar_extensao(nome: &str) -> (String, String) {
    // ".gitignore" não tem extensão; "foto.tar.gz" → base foto.tar, ext gz
    match nome.rfind('.') {
        Some(i) if i > 0 && i < nome.len() - 1 => {
            (nome[..i].to_string(), nome[i + 1..].to_string())
        }
        _ => (nome.to_string(), String::new()),
    }
}

fn nome_novo(original: &str, regras: &Regras, indice: usize) -> String {
    let (base, ext) = separar_extensao(original);
    let numero = regras.sequencia_inicio + indice as u64;
    let seq = format!("{:0>largura$}", numero, largura = regras.sequencia_largura);
    let data = if regras.data.is_empty() {
        DATA_REFERENCIA
    } else {
        &regras.data
    };
    let padrao = if regras.padrao.is_empty() {
        "{nome}"
    } else {
        &regras.padrao
    };
    let mut novo_base = padrao
        .replace("{nome}", &base)
        .replace("{n}", &seq)
        .replace("{data}", data)
        .replace("{ext}", &ext);
    for (de, para) in &regras.trocar {
        novo_base = novo_base.replace(de, para);
    }
    if regras.remover_acentos {
        novo_base = remover_acentos(&novo_base);
    }
    // caixa vale para o nome; prefixo/sufixo entram como foram escritos
    novo_base = aplicar_caixa(&novo_base, &regras.caixa);
    novo_base = format!("{}{}{}", regras.prefixo, novo_base, regras.sufixo);
    novo_base = sanitizar(&novo_base);
    if novo_base.is_empty() {
        novo_base = format!("sem-nome-{seq}");
    }
    let ext_final = match regras.caixa.as_str() {
        "minusculas" | "maiusculas" => aplicar_caixa(&ext, &regras.caixa),
        _ => ext.clone(),
    };
    if ext_final.is_empty() {
        novo_base
    } else {
        format!("{novo_base}.{ext_final}")
    }
}

/// Prévia completa: aplica as regras e marca conflitos/colisões.
/// Conflito = dois arquivos querem o mesmo nome novo (comparação sem
/// diferenciar caixa, como nos sistemas de arquivo comuns) ou o nome
/// novo colide com um arquivo que NÃO vai mudar.
pub fn previa(nomes: &[String], regras: &Regras) -> Vec<Item> {
    let mut itens: Vec<Item> = nomes
        .iter()
        .enumerate()
        .map(|(i, original)| {
            let novo = nome_novo(original, regras, i);
            Item {
                mudou: &novo != original,
                original: original.clone(),
                novo,
                conflito: None,
            }
        })
        .collect();

    let mut destinos: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, item) in itens.iter().enumerate() {
        destinos
            .entry(item.novo.to_lowercase())
            .or_default()
            .push(i);
    }
    let parados: HashSet<String> = itens
        .iter()
        .filter(|i| !i.mudou)
        .map(|i| i.original.to_lowercase())
        .collect();
    for item in itens.iter_mut() {
        let chave = item.novo.to_lowercase();
        if destinos[&chave].len() > 1 {
            item.conflito = Some(format!(
                "colisão: {} arquivos querem o nome {:?}",
                destinos[&chave].len(),
                item.novo
            ));
        } else if item.mudou && parados.contains(&chave) {
            item.conflito = Some(format!(
                "colisão: {:?} já existe e não vai mudar",
                item.novo
            ));
        }
    }
    itens
}

pub fn resumo(itens: &[Item]) -> (usize, usize, usize) {
    let conflitos = itens.iter().filter(|i| i.conflito.is_some()).count();
    let renomeados = itens.iter().filter(|i| i.mudou && i.conflito.is_none()).count();
    let iguais = itens.iter().filter(|i| !i.mudou).count();
    (renomeados, iguais, conflitos)
}

/// Manifesto de desfazer: só o que muda e não tem conflito.
pub fn manifesto(itens: &[Item]) -> Valor {
    let renomeacoes: Vec<Valor> = itens
        .iter()
        .filter(|i| i.mudou && i.conflito.is_none())
        .map(|i| {
            let mut o = BTreeMap::new();
            o.insert("de".to_string(), Valor::Texto(i.original.clone()));
            o.insert("para".to_string(), Valor::Texto(i.novo.clone()));
            Valor::Objeto(o)
        })
        .collect();
    let mut raiz = BTreeMap::new();
    raiz.insert("agente".to_string(), Valor::Texto("ara655".to_string()));
    raiz.insert("versao".to_string(), Valor::Numero(1.0));
    raiz.insert(
        "data_referencia".to_string(),
        Valor::Texto(DATA_REFERENCIA.to_string()),
    );
    raiz.insert("renomeacoes".to_string(), Valor::Lista(renomeacoes));
    Valor::Objeto(raiz)
}

/// Lê um manifesto e devolve os pares invertidos (para desfazer).
pub fn pares_para_desfazer(manifesto: &Valor) -> Result<Vec<(String, String)>, String> {
    let lista = manifesto
        .campo("renomeacoes")
        .and_then(|v| v.como_lista())
        .ok_or("manifesto sem \"renomeacoes\"")?;
    let mut pares = Vec::new();
    for item in lista {
        let de = item.campo("de").and_then(|v| v.como_texto());
        let para = item.campo("para").and_then(|v| v.como_texto());
        match (de, para) {
            (Some(de), Some(para)) => pares.push((para.to_string(), de.to_string())),
            _ => return Err("renomeação do manifesto sem de/para".to_string()),
        }
    }
    Ok(pares)
}

fn nome_seguro(nome: &str) -> Result<(), String> {
    if nome.is_empty() || nome.contains('/') || nome.contains('\\') || nome == ".." {
        return Err(format!("nome inseguro recusado: {nome:?}"));
    }
    Ok(())
}

/// Renomeia de verdade dentro de `pasta`, em duas fases via nomes
/// temporários (ciclos como a→b, b→a não se atropelam). Recusa se
/// algum destino já existir fora do lote.
pub fn aplicar_pares(pasta: &Path, pares: &[(String, String)]) -> Result<usize, String> {
    if !pasta.is_dir() {
        return Err(format!("pasta não encontrada: {}", pasta.display()));
    }
    let origens: HashSet<&str> = pares.iter().map(|(de, _)| de.as_str()).collect();
    for (de, para) in pares {
        nome_seguro(de)?;
        nome_seguro(para)?;
        if !pasta.join(de).exists() {
            return Err(format!("arquivo não encontrado: {de}"));
        }
        if pasta.join(para).exists() && !origens.contains(para.as_str()) {
            return Err(format!("destino já existe, recusando: {para}"));
        }
    }
    let mut temporarios: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (i, (de, para)) in pares.iter().enumerate() {
        let temp = pasta.join(format!(".ara655-temp-{i}"));
        std::fs::rename(pasta.join(de), &temp).map_err(|e| e.to_string())?;
        temporarios.push((temp, pasta.join(para)));
    }
    for (temp, destino) in &temporarios {
        std::fs::rename(temp, destino).map_err(|e| e.to_string())?;
    }
    Ok(pares.len())
}

pub fn itens_json(itens: &[Item]) -> Valor {
    let (renomeados, iguais, conflitos) = resumo(itens);
    let lista: Vec<Valor> = itens
        .iter()
        .map(|i| {
            let mut o = BTreeMap::new();
            o.insert("original".to_string(), Valor::Texto(i.original.clone()));
            o.insert("novo".to_string(), Valor::Texto(i.novo.clone()));
            o.insert("mudou".to_string(), Valor::Bool(i.mudou));
            o.insert(
                "conflito".to_string(),
                i.conflito.clone().map(Valor::Texto).unwrap_or(Valor::Nulo),
            );
            Valor::Objeto(o)
        })
        .collect();
    let mut raiz = BTreeMap::new();
    raiz.insert("itens".to_string(), Valor::Lista(lista));
    raiz.insert("total".to_string(), Valor::Numero(itens.len() as f64));
    raiz.insert("renomeados".to_string(), Valor::Numero(renomeados as f64));
    raiz.insert("iguais".to_string(), Valor::Numero(iguais as f64));
    raiz.insert("conflitos".to_string(), Valor::Numero(conflitos as f64));
    Valor::Objeto(raiz)
}

/// Entrada do manifesto de prévia: {"arquivos":[...],"regras":{...}}.
pub fn previa_de_json(entrada: &str) -> Result<Vec<Item>, String> {
    let dados = json::parse(entrada)?;
    let arquivos = dados
        .campo("arquivos")
        .and_then(|v| v.como_lista())
        .ok_or("informe {\"arquivos\":[\"nome\", ...], \"regras\":{...}}")?;
    let nomes: Vec<String> = arquivos
        .iter()
        .map(|v| {
            v.como_texto()
                .map(str::to_string)
                .ok_or_else(|| "arquivos precisa ser lista de nomes".to_string())
        })
        .collect::<Result<_, _>>()?;
    let regras = match dados.campo("regras") {
        Some(r) => Regras::de_json(r)?,
        None => Regras::default(),
    };
    Ok(previa(&nomes, &regras))
}

pub const ARQUIVOS_DEMO: [&str; 7] = [
    "Foto Férias Praia.JPG",
    "Foto Férias Montanha.JPG",
    "PRAIA.jpg",
    "praia.JPG",
    "Relatório Final (2).pdf",
    "IMG_2041.png",
    "ja-esta-bom.txt",
];

pub fn regras_demo() -> Regras {
    Regras {
        caixa: "minusculas".to_string(),
        remover_acentos: true,
        trocar: vec![(" ".to_string(), "-".to_string())],
        ..Regras::default()
    }
}

pub fn demo() -> String {
    let itens = previa(
        &ARQUIVOS_DEMO.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &regras_demo(),
    );
    let mut raiz = match itens_json(&itens) {
        Valor::Objeto(o) => o,
        _ => unreachable!(),
    };
    raiz.insert(
        "data_referencia".to_string(),
        Valor::Texto(DATA_REFERENCIA.to_string()),
    );
    raiz.insert("simulacao_local".to_string(), Valor::Bool(true));
    raiz.insert("manifesto_desfazer".to_string(), manifesto(&itens));
    json::serializar(&Valor::Objeto(raiz))
}

pub fn relatorio_demo() -> String {
    let itens = previa(
        &ARQUIVOS_DEMO.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &regras_demo(),
    );
    let (renomeados, iguais, conflitos) = resumo(&itens);
    let mut linhas = vec![
        format!("ARA 655 · Renomeador em Massa — demo offline (referência {DATA_REFERENCIA})"),
        "Rotuladora carregada: regras = minúsculas + sem acentos + espaço→hífen.".to_string(),
        "Prévia apenas: nenhum arquivo real é tocado.".to_string(),
        String::new(),
    ];
    for item in &itens {
        if let Some(conflito) = &item.conflito {
            linhas.push(format!(
                "  {:<28} → {:<28} ⚠ {conflito}",
                item.original, item.novo
            ));
        } else if item.mudou {
            linhas.push(format!("  {:<28} → {}", item.original, item.novo));
        } else {
            linhas.push(format!("  {:<28} (já está bom, não muda)", item.original));
        }
    }
    linhas.push(String::new());
    linhas.push(format!(
        "Resumo: {} arquivos · {renomeados} renomeados · {iguais} iguais · {conflitos} em conflito (não renomeados)",
        itens.len()
    ));
    linhas.push(
        "O manifesto de desfazer guarda de→para de cada renomeação segura.".to_string(),
    );
    linhas.join("\n") + "\n"
}

pub fn mascarar(texto: &str) -> String {
    // segredos óbvios em mensagens de erro
    let mut saida = texto.to_string();
    for chave in ["token=", "senha=", "password=", "secret="] {
        if let Some(i) = saida.to_lowercase().find(chave) {
            let fim = saida[i + chave.len()..]
                .find(char::is_whitespace)
                .map(|j| i + chave.len() + j)
                .unwrap_or(saida.len());
            saida.replace_range(i + chave.len()..fim, "••••");
        }
    }
    saida
}
