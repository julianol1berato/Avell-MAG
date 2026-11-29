#!/usr/bin/env python3
"""Monta as imagens do README (docs/img/) a partir das capturas do autoteste.

As capturas vêm do teclado simulado, com os quadros do curso ao vivo:
    MAG82_TESTE_QUADROS=90 scripts/teste-interface.sh dist/telas
    scripts/imagens-do-readme.py dist/telas
Precisa do Pillow (python3-pil).
"""
import glob
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

SAIDA = Path("docs/img")
LARGURA = 820


def tela(pasta, nome):
    return Image.open(Path(pasta) / f"tela-{nome}.png").convert("RGB")


def recorte(imagem, caixa, largura=LARGURA):
    parte = imagem.crop(caixa)
    return parte.resize((largura, round(parte.height * largura / parte.width)), Image.LANCZOS)


def arredondar(imagem, raio):
    mascara = Image.new("L", imagem.size, 0)
    ImageDraw.Draw(mascara).rounded_rectangle((0, 0, *imagem.size), raio, fill=255)
    saida = imagem.convert("RGBA")
    saida.putalpha(mascara)
    return saida


def fundo(tamanho):
    """Fundo escuro com um brilho quente em cima à esquerda e um frio embaixo à direita."""
    largura, altura = tamanho
    base = Image.new("RGB", tamanho, (16, 17, 24))
    for centro, cor, raio in (((0.12, 0.05), (150, 62, 12), 0.55), ((0.95, 1.0), (62, 40, 130), 0.6)):
        mancha = Image.new("L", tamanho, 0)
        x, y, r = centro[0] * largura, centro[1] * altura, raio * largura
        ImageDraw.Draw(mancha).ellipse((x - r, y - r, x + r, y + r), fill=150)
        mancha = mancha.filter(ImageFilter.GaussianBlur(largura / 7))
        base = Image.composite(Image.new("RGB", tamanho, cor), base, mancha)
    return base


def janela(quadro, captura, posicao, largura):
    """Cola uma captura como janela: cantos arredondados, sombra e um fio de borda."""
    altura = round(captura.height * largura / captura.width)
    j = arredondar(captura.resize((largura, altura), Image.LANCZOS), 16)
    sombra = Image.new("RGBA", quadro.size, (0, 0, 0, 0))
    ImageDraw.Draw(sombra).rounded_rectangle(
        (posicao[0] - 6, posicao[1] + 14, posicao[0] + largura + 6, posicao[1] + altura + 26), 22, fill=(0, 0, 0, 170)
    )
    quadro.alpha_composite(sombra.filter(ImageFilter.GaussianBlur(22)))
    quadro.alpha_composite(j, posicao)
    ImageDraw.Draw(quadro).rounded_rectangle(
        (posicao[0], posicao[1], posicao[0] + largura - 1, posicao[1] + altura - 1), 16, outline=(255, 255, 255, 40)
    )


def salvar_gif(quadros, caminho, duracao):
    """Uma paleta só para todos os quadros, e só o que muda de um quadro para o outro."""
    amostra = Image.new("RGB", (quadros[0].width, quadros[0].height * min(len(quadros), 6)))
    for i, q in enumerate(quadros[:: max(1, len(quadros) // 6)][:6]):
        amostra.paste(q, (0, i * q.height))
    paleta = amostra.quantize(colors=128, method=Image.MEDIANCUT, dither=Image.Dither.NONE)
    indexados = [q.quantize(palette=paleta, dither=Image.Dither.NONE) for q in quadros]
    indexados[0].save(caminho, save_all=True, append_images=indexados[1:], duration=duracao, loop=0, optimize=True, disposal=1)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    pasta = sys.argv[1]
    SAIDA.mkdir(parents=True, exist_ok=True)

    # abertura: a página Teclas com o curso ao vivo, e a Iluminação atrás
    quadro = fundo((1600, 1000)).convert("RGBA")
    janela(quadro, tela(pasta, "luz"), (640, 60), 900)
    janela(quadro, tela(pasta, "teclas-curso"), (60, 170), 900)
    arredondar(quadro.convert("RGB"), 28).save(SAIDA / "hero.png", optimize=True)

    # curso ao vivo: um ciclo da tecla descendo até o fundo e voltando
    nomes = sorted(glob.glob(str(Path(pasta) / "tela-quadro-*.png")))
    if len(nomes) < 80:
        sys.exit("faltam os quadros do curso ao vivo: rode o autoteste com MAG82_TESTE_QUADROS=90")
    quadros = [recorte(Image.open(n).convert("RGB"), (30, 52, 990, 700)) for n in nomes]
    # começa no quadro mais parecido com o seguinte ao último, para o laço não dar tranco
    ciclo = 40
    diferenca = lambda a, b: sum(ImageChops.difference(a, b).convert("L").resize((40, 28)).tobytes())
    inicio = min(range(len(quadros) - ciclo), key=lambda i: diferenca(quadros[i], quadros[i + ciclo]))
    salvar_gif(quadros[inicio : inicio + ciclo], SAIDA / "curso-ao-vivo.gif", 60)

    # passeio pelas telas
    passeio = [
        "teclas-curso",
        "teclas-com-modificadores",
        "teclas-cor",
        "predefinicao-de-par-montada",
        "predefinicao-avancada-montada",
        "luz",
        "luz-lateral",
        "macros-digitados",
        "disp",
    ]
    salvar_gif([recorte(tela(pasta, n), (0, 0, 1020, 880)) for n in passeio], SAIDA / "tour.gif", 1900)

    # um recorte por recurso
    recortes = {
        "recurso-atuacao": ("teclas-repetir-ajuste", (80, 548, 940, 880)),
        "recurso-atalhos-fn": ("teclas-fn", (30, 50, 990, 470)),
        "recurso-avancadas": ("predefinicao-avancada-montada", (80, 505, 940, 880)),
        "recurso-macros": ("macros-digitar", (235, 232, 785, 650)),
        "recurso-iluminacao": ("luz", (190, 50, 830, 520)),
        "recurso-lateral": ("luz-lateral", (190, 50, 830, 620)),
        "recurso-dispositivo": ("disp", (200, 60, 820, 510)),
        "recurso-calibracao": ("calibracao", (140, 60, 880, 700)),
    }
    for nome, (origem, caixa) in recortes.items():
        arredondar(recorte(tela(pasta, origem), caixa), 12).save(SAIDA / f"{nome}.png", optimize=True)

    # a janela no tamanho mínimo, nas três páginas
    lado = fundo((1240, 480)).convert("RGBA")
    for i, nome in enumerate(("r800x800-atuacao", "r800x800-luz", "r800x800-disp")):
        janela(lado, tela(pasta, nome), (30 + i * 400, 40), 380)
    arredondar(lado.convert("RGB"), 20).save(SAIDA / "recurso-adaptavel.png", optimize=True)

    for arquivo in sorted(SAIDA.glob("*")):
        print(f"{arquivo}  {arquivo.stat().st_size // 1024} kB")


if __name__ == "__main__":
    main()
