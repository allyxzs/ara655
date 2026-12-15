//! ARA 655 — Renomeador em Massa (CLI + servidor local 127.0.0.1:6550).

use ara655::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 655 Renomeador em Massa — a rotuladora dos seus arquivos.

Uso: ara655 <comando> [opções]

Comandos:
  demo                          demonstração offline (prévia, nada é tocado)
  demo --json                   a mesma demo em JSON (com manifesto)
  previa exemplo/lote.json      prévia a partir de {arquivos, regras} (JSON)
  renomear PASTA --regras exemplo/regras.json
                                prévia dos arquivos da pasta (padrão)
  renomear PASTA --regras R.json --aplicar [--manifesto desfazer.json]
                                renomeia de verdade (duas fases) e grava
                                o manifesto para desfazer
  desfazer MANIFESTO PASTA      prévia do desfazer (padrão)
  desfazer MANIFESTO PASTA --aplicar
                                desfaz de verdade usando o manifesto
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:6550
  --version / --help

Regras: padrao ({nome} {n} {data} {ext}), prefixo, sufixo, caixa
(manter/minusculas/maiusculas/titulo), remover_acentos, trocar
[[de,para],...], sequencia_inicio, sequencia_largura, data.
Conflitos/colisões são marcados na prévia e nunca renomeados.
Demo e prévia não tocam arquivos reais. Tudo local, sem rede.
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn imprimir_previa(itens: &[nucleo::Item]) {
    for item in itens {
        if let Some(conflito) = &item.conflito {
            println!("  {:<32} → {:<32} ⚠ {conflito}", item.original, item.novo);
        } else if item.mudou {
            println!("  {:<32} → {}", item.original, item.novo);
        } else {
            println!("  {:<32} (não muda)", item.original);
        }
    }
    let (renomeados, iguais, conflitos) = nucleo::resumo(itens);
    println!(
        "Resumo: {} arquivos · {renomeados} renomeados · {iguais} iguais · {conflitos} em conflito",
        itens.len()
    );
}

fn nomes_da_pasta(pasta: &Path) -> Result<Vec<String>, String> {
    if !pasta.is_dir() {
        return Err(format!("pasta não encontrada: {}", pasta.display()));
    }
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    nomes.sort();
    Ok(nomes)
}

fn renomear(args: &[String]) -> Result<(), String> {
    let pasta = args.first().ok_or("informe a pasta")?;
    let caminho_regras = opcao(args, "--regras").ok_or("informe --regras regras.json")?;
    let regras = nucleo::Regras::de_json(&json::parse(&ler_arquivo(&caminho_regras)?)?)?;
    let nomes = nomes_da_pasta(Path::new(pasta))?;
    let itens = nucleo::previa(&nomes, &regras);
    imprimir_previa(&itens);
    if !args.iter().any(|a| a == "--aplicar") {
        println!("Prévia: nada foi renomeado. Repita com --aplicar para executar.");
        return Ok(());
    }
    let manifesto = nucleo::manifesto(&itens);
    let pares: Vec<(String, String)> = itens
        .iter()
        .filter(|i| i.mudou && i.conflito.is_none())
        .map(|i| (i.original.clone(), i.novo.clone()))
        .collect();
    let feitos = nucleo::aplicar_pares(Path::new(pasta), &pares)?;
    let destino_manifesto = opcao(args, "--manifesto")
        .unwrap_or_else(|| "ara655-desfazer.json".to_string());
    std::fs::write(
        &destino_manifesto,
        json::serializar(&manifesto) + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Renomeados de verdade: {feitos} (conflitos não tocados). \
         Manifesto para desfazer em {destino_manifesto}."
    );
    Ok(())
}

fn desfazer(args: &[String]) -> Result<(), String> {
    let caminho_manifesto = args.first().ok_or("informe o manifesto")?;
    let pasta = args.get(1).ok_or("informe a pasta")?;
    let manifesto = json::parse(&ler_arquivo(caminho_manifesto)?)?;
    let pares = nucleo::pares_para_desfazer(&manifesto)?;
    for (de, para) in &pares {
        println!("  {de:<32} → {para}");
    }
    if !args.iter().any(|a| a == "--aplicar") {
        println!(
            "Prévia do desfazer: {} renomeação(ões). Repita com --aplicar.",
            pares.len()
        );
        return Ok(());
    }
    let feitos = nucleo::aplicar_pares(Path::new(pasta), &pares)?;
    println!("Desfeitas de verdade: {feitos} renomeação(ões).");
    Ok(())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = vec![0u8; 262144];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara655\",\"porta\":6550}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/previa") => match nucleo::previa_de_json(&corpo) {
            Ok(itens) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &json::serializar(&nucleo::itens_json(&itens)),
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"ok\":false,\"erro\":{}}}", json::texto(&nucleo::mascarar(&e))),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"ok\":false,\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 655 Renomeador em Massa em http://127.0.0.1:{porta} (Ctrl+C para guardar a rotuladora)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara655 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            if resto.iter().any(|a| a == "--json") {
                println!("{}", nucleo::demo());
            } else {
                print!("{}", nucleo::relatorio_demo());
            }
            Ok(())
        }
        "previa" => {
            let caminho = resto.first().ok_or("informe o manifesto JSON")?;
            let itens = nucleo::previa_de_json(&ler_arquivo(caminho)?)?;
            imprimir_previa(&itens);
            Ok(())
        }
        "renomear" => renomear(resto),
        "desfazer" => desfazer(resto),
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(6550);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {}", nucleo::mascarar(&e));
            ExitCode::from(1)
        }
    }
}
