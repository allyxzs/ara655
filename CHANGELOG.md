# Changelog

## 1.0.0 — 2026-12-15

- Lançamento do ARA 655 Renomeador em Massa: arquivos renomeados por
  regras inteligentes, local e privado, em Rust (só stdlib, zero
  crates externas).
- Regras combináveis: padrão com `{nome}`/`{n}`/`{data}`/`{ext}`,
  prefixo, sufixo, caixa (minúsculas/MAIÚSCULAS/Título), remoção de
  acentos, trocas de texto, sequência com início/largura e data fixa;
  caracteres inválidos são sanitizados.
- Prévia completa com detecção de conflitos/colisões (dois arquivos
  querendo o mesmo nome, ou colisão com quem não muda) — conflito
  nunca é renomeado. Demo e prévia não tocam arquivos reais.
- Renomear de verdade só na pasta indicada com `--aplicar`, em duas
  fases via nomes temporários (ciclos não se atropelam), gravando
  manifesto JSON de desfazer; `desfazer` reverte pelo manifesto.
- Interface-objeto: rotuladora/etiquetadora de preços de mercado,
  com rolo de etiquetas e fita impressa com os nomes novos. Servidor
  só em `127.0.0.1:6550`, com API JSON (`/api/health`, `/api/demo`,
  `POST /api/previa`).
- CLI com `demo` determinística offline, `previa`, `renomear`,
  `desfazer`, `grafico`, `serve`, `--version` e `--help`.
