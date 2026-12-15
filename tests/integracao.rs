use ara655::{grafico, json, nucleo};
use nucleo::Regras;

fn nomes(lista: &[&str]) -> Vec<String> {
    lista.iter().map(|s| s.to_string()).collect()
}

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"total\":7"), "{d}");
    assert!(d.contains("\"renomeados\":4"), "{d}");
    assert!(d.contains("\"iguais\":1"), "{d}");
    assert!(d.contains("\"conflitos\":2"), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
    assert!(d.contains("foto-ferias-praia.jpg"), "{d}");
    assert_eq!(nucleo::relatorio_demo(), nucleo::relatorio_demo());
}

#[test]
fn acentos_caixa_e_troca() {
    let regras = Regras {
        caixa: "minusculas".to_string(),
        remover_acentos: true,
        trocar: vec![(" ".to_string(), "-".to_string())],
        ..Regras::default()
    };
    let itens = nucleo::previa(&nomes(&["Relatório Final.PDF"]), &regras);
    assert_eq!(itens[0].novo, "relatorio-final.pdf");
    assert!(itens[0].mudou);
    assert_eq!(nucleo::remover_acentos("Ação Ñandú"), "Acao Nandu");
}

#[test]
fn padrao_sequencia_e_data() {
    let regras = Regras {
        padrao: "ferias-{data}-{n}".to_string(),
        sequencia_inicio: 7,
        sequencia_largura: 2,
        ..Regras::default()
    };
    let itens = nucleo::previa(&nomes(&["a.jpg", "b.jpg"]), &regras);
    assert_eq!(itens[0].novo, "ferias-2026-12-15-07.jpg");
    assert_eq!(itens[1].novo, "ferias-2026-12-15-08.jpg");
}

#[test]
fn prefixo_sufixo_e_titulo() {
    let regras = Regras {
        prefixo: "2026-".to_string(),
        sufixo: "-final".to_string(),
        caixa: "titulo".to_string(),
        ..Regras::default()
    };
    let itens = nucleo::previa(&nomes(&["relatorio mensal.txt"]), &regras);
    assert_eq!(itens[0].novo, "2026-Relatorio Mensal-final.txt");
}

#[test]
fn conflito_dois_querem_o_mesmo_nome() {
    let regras = Regras {
        caixa: "minusculas".to_string(),
        ..Regras::default()
    };
    let itens = nucleo::previa(&nomes(&["PRAIA.jpg", "praia.JPG", "outra.txt"]), &regras);
    assert!(itens[0].conflito.is_some());
    assert!(itens[1].conflito.is_some());
    assert!(itens[2].conflito.is_none());
    let (renomeados, _iguais, conflitos) = nucleo::resumo(&itens);
    assert_eq!((renomeados, conflitos), (0, 2));
}

#[test]
fn conflito_com_quem_nao_muda() {
    let regras = Regras {
        padrao: "fixo".to_string(),
        ..Regras::default()
    };
    // "fixo.txt" já está no nome final (não muda); "outro.txt" quer o mesmo
    let itens = nucleo::previa(&nomes(&["fixo.txt", "outro.txt"]), &regras);
    assert!(itens.iter().all(|i| i.conflito.is_some()));
}

#[test]
fn sanitiza_caracteres_invalidos() {
    assert_eq!(nucleo::sanitizar("a/b:c*d?e"), "a-b-c-d-e");
    let regras = Regras {
        padrao: "nome: {nome}".to_string(),
        ..Regras::default()
    };
    let itens = nucleo::previa(&nomes(&["x.txt"]), &regras);
    assert_eq!(itens[0].novo, "nome- x.txt");
}

#[test]
fn manifesto_e_desfazer_ida_e_volta() {
    let itens = nucleo::previa(
        &nomes(&nucleo::ARQUIVOS_DEMO),
        &nucleo::regras_demo(),
    );
    let manifesto = nucleo::manifesto(&itens);
    let pares = nucleo::pares_para_desfazer(&manifesto).unwrap();
    assert_eq!(pares.len(), 4); // só os seguros, sem conflito
    assert!(pares.contains(&(
        "foto-ferias-praia.jpg".to_string(),
        "Foto Férias Praia.JPG".to_string()
    )));
    // manifesto serializa e relê igual
    let relido = json::parse(&json::serializar(&manifesto)).unwrap();
    assert_eq!(nucleo::pares_para_desfazer(&relido).unwrap(), pares);
}

#[test]
fn aplicar_e_desfazer_em_pasta_temporaria() {
    let pasta = std::env::temp_dir().join(format!("ara655-teste-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(pasta.join("Foto Praia.JPG"), "foto").unwrap();
    std::fs::write(pasta.join("a.txt"), "A").unwrap();
    std::fs::write(pasta.join("b.txt"), "B").unwrap();
    // ciclo a↔b não pode se atropelar (duas fases)
    let pares = vec![
        ("a.txt".to_string(), "b.txt".to_string()),
        ("b.txt".to_string(), "a.txt".to_string()),
        ("Foto Praia.JPG".to_string(), "foto-praia.jpg".to_string()),
    ];
    assert_eq!(nucleo::aplicar_pares(&pasta, &pares).unwrap(), 3);
    assert_eq!(std::fs::read_to_string(pasta.join("a.txt")).unwrap(), "B");
    assert_eq!(std::fs::read_to_string(pasta.join("b.txt")).unwrap(), "A");
    assert!(pasta.join("foto-praia.jpg").exists());
    // destino existente fora do lote é recusado
    let erro = nucleo::aplicar_pares(
        &pasta,
        &[("a.txt".to_string(), "foto-praia.jpg".to_string())],
    );
    assert!(erro.is_err());
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn previa_de_json_e_erros() {
    let itens = nucleo::previa_de_json(
        "{\"arquivos\":[\"Foto.JPG\"],\"regras\":{\"caixa\":\"minusculas\"}}",
    )
    .unwrap();
    assert_eq!(itens[0].novo, "foto.jpg");
    assert!(nucleo::previa_de_json("{}").is_err());
    assert!(nucleo::previa_de_json(
        "{\"arquivos\":[],\"regras\":{\"caixa\":\"gritando\"}}"
    )
    .is_err());
}

#[test]
fn json_parser_e_escapes() {
    let v = json::parse("{\"a\":\"oi \\\"mundo\\\" ç\",\"n\":42,\"b\":true,\"l\":[1,null]}")
        .unwrap();
    assert_eq!(v.campo("a").unwrap().como_texto(), Some("oi \"mundo\" ç"));
    assert_eq!(v.campo("n").unwrap().como_numero(), Some(42.0));
    assert_eq!(json::parse(&json::serializar(&v)).unwrap(), v);
    assert!(json::parse("não é json").is_err());
    assert!(json::parse("{} lixo").is_err());
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("7 arquivos"), "{g}");
    assert!(g.contains("4 renomeados"), "{g}");
    assert!(g.contains("foto-ferias-praia.jpg"), "{g}");
}
