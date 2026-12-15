//! SVG determinístico gerado pelo próprio código a partir da demo:
//! renomeados × iguais × conflitos e as etiquetas da prévia.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let itens = nucleo::previa(
        &nucleo::ARQUIVOS_DEMO
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        &nucleo::regras_demo(),
    );
    let (renomeados, iguais, conflitos) = nucleo::resumo(&itens);
    let barras: [(&str, usize, &str); 3] = [
        ("renomeados", renomeados, "#b5533c"),
        ("iguais", iguais, "#7d8b74"),
        ("conflitos", conflitos, "#a31621"),
    ];
    let max = barras.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let (l, altura_barra, topo) = (760, 40, 96);
    let h = topo + barras.len() * altura_barra + 150;
    let (x0, largura_max) = (190, 420);
    let mut partes = vec![
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{h}\" viewBox=\"0 0 {l} {h}\" role=\"img\">"),
        format!("<rect width=\"{l}\" height=\"{h}\" fill=\"#f7f2e7\"/>"),
        "<text x=\"32\" y=\"40\" font-family=\"Georgia, serif\" font-size=\"24\" fill=\"#33261d\">ARA 655 · prévia da demonstração</text>".to_string(),
        format!("<text x=\"32\" y=\"64\" font-family=\"monospace\" font-size=\"13\" fill=\"#5a5648\">{} arquivos · {renomeados} renomeados · {iguais} iguais · {conflitos} conflitos</text>", itens.len()),
    ];
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let y = topo + i * altura_barra;
        let w = ((valor * largura_max) / max).max(2);
        partes.push(format!("<text x=\"{}\" y=\"{}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"13\" fill=\"#33261d\">{rotulo}</text>", x0 - 12, y + 18));
        partes.push(format!("<rect x=\"{x0}\" y=\"{y}\" width=\"{w}\" height=\"24\" rx=\"3\" fill=\"{cor}\"/>"));
        partes.push(format!("<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"13\" fill=\"#33261d\">{valor}</text>", x0 + w + 10, y + 18));
    }
    let y_etiquetas = topo + barras.len() * altura_barra + 26;
    partes.push(format!("<text x=\"32\" y=\"{y_etiquetas}\" font-family=\"monospace\" font-size=\"13\" fill=\"#5a5648\">etiquetas que saem da rotuladora (prévia, nada renomeado de verdade):</text>"));
    for (i, item) in itens.iter().filter(|i| i.mudou && i.conflito.is_none()).take(3).enumerate() {
        let y = y_etiquetas + 14 + i * 30;
        partes.push(format!("<rect x=\"32\" y=\"{y}\" width=\"330\" height=\"24\" rx=\"4\" fill=\"#fffdf4\" stroke=\"#b5533c\" stroke-width=\"2\"/>"));
        partes.push(format!("<text x=\"44\" y=\"{}\" font-family=\"monospace\" font-size=\"13\" fill=\"#33261d\">{} → {}</text>", y + 17, item.original, item.novo));
    }
    partes.push("</svg>".to_string());
    partes.join("\n") + "\n"
}
