#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: rotuladora de preços de mercado (corpo vermelho, rolo de
etiquetas, cabo e gatilho) imprimindo a fita de etiquetas com os
nomes novos da demo; no GIF as etiquetas saem uma a uma.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460

ETIQUETAS = [
    ("foto-ferias-praia.jpg", "de: Foto Férias Praia.JPG", False),
    ("foto-ferias-montanha.jpg", "de: Foto Férias Montanha.JPG", False),
    ("praia.jpg", "⚠ colisão: 2 arquivos querem este nome", True),
    ("relatorio-final-(2).pdf", "de: Relatório Final (2).pdf", False),
]


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf",
             "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"]
    for nome in nomes:
        for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
            caminho = pasta + nome
            if os.path.exists(caminho):
                return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(quantas):
    img = Image.new("RGB", (L, A), (239, 230, 212))
    dr = ImageDraw.Draw(img)
    for x in range(0, L, 48):
        dr.line([(x, 0), (x, A)], fill=(231, 219, 196), width=2)
    dr.text((410, 30), "ARA 655 — Renomeador em Massa", font=fonte(30, True),
            fill=(140, 47, 34), anchor="mm")
    dr.text((410, 60), "rotuladora de regras · 127.0.0.1:6550 · prévia sem tocar em nada",
            font=fonte(16), fill=(122, 106, 85), anchor="mm")
    # cabo e gatilho
    dr.rounded_rectangle([128, 268, 214, 402], 26, fill=(168, 58, 40),
                         outline=(110, 33, 21), width=5)
    dr.rounded_rectangle([214, 278, 240, 372], 12, fill=(51, 38, 29))
    # corpo da rotuladora
    dr.rounded_rectangle([70, 108, 420, 292], 52, fill=(201, 79, 56),
                         outline=(110, 33, 21), width=6)
    dr.text((104, 142), "ROTULADORA 655", font=fonte(25, True), fill=(253, 246, 227))
    dr.text((104, 178), "padrão · data · sequência", font=fonte(16), fill=(243, 217, 200))
    dr.text((104, 202), "caixa · acentos · trocas", font=fonte(16), fill=(243, 217, 200))
    dr.text((104, 238), "conflito não renomeia", font=fonte(16, True), fill=(253, 246, 227))
    # rolo de etiquetas
    dr.ellipse([300, 66, 424, 190], fill=(255, 253, 244), outline=(110, 33, 21), width=6)
    for r in (48, 36):
        dr.ellipse([362 - r, 128 - r, 362 + r, 128 + r], outline=(216, 205, 176), width=5)
    dr.ellipse([344, 110, 380, 146], fill=(138, 106, 53))
    # boca de saída
    dr.rectangle([404, 150, 440, 196], fill=(110, 33, 21))
    # fita de etiquetas impressas
    for i in range(quantas):
        nome, sub, conflito = ETIQUETAS[i]
        x = 440 + i * 14
        y = 118 + i * 74
        cor = (163, 22, 33) if conflito else (181, 83, 60)
        dr.rounded_rectangle([x, y, 796, y + 62], 7, fill=(255, 253, 244),
                             outline=cor, width=4)
        for yy in range(y + 6, y + 58, 12):
            dr.line([(x + 10, yy), (x + 10, yy + 6)], fill=cor, width=4)
        dr.text((x + 24, y + 10), nome, font=fonte(17, True),
                fill=(163, 22, 33) if conflito else (51, 38, 29))
        dr.text((x + 24, y + 36), sub, font=fonte(13), fill=(122, 106, 85))
    dr.text((410, 434), "demo: 7 arquivos · 4 renomeados · 1 igual · 2 em conflito",
            font=fonte(16), fill=(140, 47, 34), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(4).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(min(1 + i // 3, 4)) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
