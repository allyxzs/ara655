# ARA 655 · Renomeador em Massa

![Demonstração do ARA 655: a rotuladora imprimindo etiquetas com os nomes novos, uma em conflito](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 655: rotuladora de preços vermelha imprimindo uma etiqueta">

> **A rotuladora dos seus arquivos: regras inteligentes, prévia honesta e botão de desfazer.**

Arquivos renomeados **em massa** por regras combináveis — padrão,
data, sequência, caixa, acentos, trocas — com **prévia completa**,
detecção de **conflitos/colisões** e **manifesto para desfazer**.
Local e privado, em Rust só com a biblioteca padrão, **zero crates
externas**, servidor só em `127.0.0.1:6550`. A demo e a prévia
**nunca tocam arquivos reais**; renomear de verdade só na pasta que
você indicar, com `--aplicar`.

## O que ele faz

- **Regras combináveis** (JSON):
  - `padrao` com `{nome}`, `{n}` (sequência), `{data}` e `{ext}` —
    ex.: `"ferias-{n}"`, `"{data}-{nome}"`;
  - `prefixo` e `sufixo`;
  - `caixa`: `manter`, `minusculas`, `maiusculas`, `titulo`
    (vale também para a extensão);
  - `remover_acentos`: `Relatório` → `relatorio`;
  - `trocar`: pares `[[" ", "-"], ["IMG_", "foto-"]]` em ordem;
  - `sequencia_inicio` e `sequencia_largura` (zeros à esquerda);
  - `data` fixa para o `{data}` (padrão: referência da demo).
  - Caracteres inválidos (`/ \ : * ? " < > |`) são sanitizados.
- **Prévia com conflitos**: dois arquivos querendo o mesmo nome novo
  (comparação sem diferenciar caixa, como nos sistemas de arquivo
  comuns) ou colisão com um arquivo que não vai mudar são marcados
  ⚠ — e **conflito nunca é renomeado**.
- **Desfazer via manifesto**: ao aplicar, grava um JSON com cada
  `de → para` seguro; `desfazer` mostra a prévia da reversão e, com
  `--aplicar`, volta tudo como era.
- **Aplicação segura**: renomeação em **duas fases** via nomes
  temporários, então ciclos (`a→b`, `b→a`) não se atropelam; destino
  já existente fora do lote faz a operação ser recusada; nomes com
  `/` ou `..` são recusados.
- **Interface-objeto**: uma rotuladora/etiquetadora de preços de
  mercado — corpo vermelho, rolo de etiquetas, cabo, gatilho e a
  fita de etiquetas impressas com os nomes novos (a do conflito sai
  em vermelho).

## A demonstração (offline, valores reais)

Sete nomes fictícios fixos (referência 2026-12-15), regras
minúsculas + sem acentos + espaço→hífen. Repare na colisão:
`PRAIA.jpg` e `praia.JPG` querem o mesmo nome — os dois ficam de
fora da renomeação:

```console
$ ./bin/ara655 demo
ARA 655 · Renomeador em Massa — demo offline (referência 2026-12-15)
Rotuladora carregada: regras = minúsculas + sem acentos + espaço→hífen.
Prévia apenas: nenhum arquivo real é tocado.

  Foto Férias Praia.JPG        → foto-ferias-praia.jpg
  Foto Férias Montanha.JPG     → foto-ferias-montanha.jpg
  PRAIA.jpg                    → praia.jpg                    ⚠ colisão: 2 arquivos querem o nome "praia.jpg"
  praia.JPG                    → praia.jpg                    ⚠ colisão: 2 arquivos querem o nome "praia.jpg"
  Relatório Final (2).pdf      → relatorio-final-(2).pdf
  IMG_2041.png                 → img_2041.png
  ja-esta-bom.txt              (já está bom, não muda)

Resumo: 7 arquivos · 4 renomeados · 1 iguais · 2 em conflito (não renomeados)
O manifesto de desfazer guarda de→para de cada renomeação segura.
```

![Print da rotuladora do ARA 655 imprimindo etiquetas](assets/print.png)

![Gráfico da prévia da demonstração: renomeados, iguais e conflitos](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Sem baixar crate nenhuma:

```console
./bin/ara655 demo                                   # demonstração offline
./bin/ara655 previa exemplo/lote.json               # prévia do manifesto
./bin/ara655 renomear ~/fotos --regras exemplo/regras.json            # prévia da pasta
./bin/ara655 renomear ~/fotos --regras exemplo/regras.json --aplicar  # renomeia + manifesto
./bin/ara655 desfazer ara655-desfazer.json ~/fotos           # prévia do desfazer
./bin/ara655 desfazer ara655-desfazer.json ~/fotos --aplicar # desfaz de verdade
./bin/ara655 grafico                                # gera assets/grafico.svg
./bin/ara655 serve                                  # rotuladora web em http://127.0.0.1:6550/
./bin/ara655 --version
```

O manifesto de prévia é `{"arquivos":[...], "regras":{...}}`
(veja [`exemplo/lote.json`](exemplo/lote.json)); o de regras é só o
objeto de regras ([`exemplo/regras.json`](exemplo/regras.json)).

## API local

| Rota | O que faz |
| --- | --- |
| `GET /` | rotuladora de preços (UI) |
| `GET /api/health` | `{"ok":true,"agente":"ara655","porta":6550}` |
| `GET /api/demo` | a demonstração em JSON (com manifesto) |
| `POST /api/previa` | `{arquivos:[...], regras:{...}}` → prévia com conflitos |

## Testes

```console
make check   # cargo test + demo + prévia de exemplo + gráfico byte a byte
```

Testes de núcleo (acentos/caixa/trocas, padrão com sequência e data,
conflitos dos dois tipos, sanitização, manifesto ida e volta,
aplicar/desfazer em pasta temporária com ciclo `a↔b`), JSON próprio,
demo e gráfico determinísticos.

## Privacidade

Tudo roda na sua máquina: servidor só em `127.0.0.1:6550`, nenhuma
requisição externa, nenhuma credencial pedida ou gravada. Sem
`--aplicar`, nenhum arquivo é tocado — e com ele, só os da pasta
indicada, sem conflito, com manifesto para voltar atrás.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
