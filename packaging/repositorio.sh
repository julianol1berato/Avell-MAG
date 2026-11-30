#!/usr/bin/env bash
# Monta os repositórios de pacotes (APT e DNF), assinados, a partir dos .deb e .rpm das versões.
# O resultado é uma pasta pronta para servir como site: quem a adiciona ao sistema recebe as
# versões novas pelo gerenciador de pacotes.
# Uso: packaging/repositorio.sh PASTA-DOS-PACOTES PASTA-DE-SAIDA ID-DA-CHAVE ENDERECO
#   (precisa de dpkg-dev, apt-utils, rpm, createrepo-c e gnupg, com a chave já no chaveiro)
set -euo pipefail
PACOTES="${1:?uso: packaging/repositorio.sh PASTA-DOS-PACOTES PASTA-DE-SAIDA ID-DA-CHAVE ENDERECO}"
SAIDA="${2:?falta a pasta de saída}"
CHAVE="${3:?falta o ID da chave}"
ENDERECO="${4:?falta o endereço onde o repositório vai ficar}"
ENDERECO="${ENDERECO%/}"
ls "$PACOTES"/*.deb > /dev/null 2>&1 || { echo "nenhum .deb em $PACOTES"; exit 1; }
ls "$PACOTES"/*.rpm > /dev/null 2>&1 || { echo "nenhum .rpm em $PACOTES"; exit 1; }
rm -rf "$SAIDA"
mkdir -p "$SAIDA/apt/pool/main" "$SAIDA/apt/dists/stable/main/binary-amd64" "$SAIDA/rpm"

# a chave pública, nos dois formatos que os gerenciadores pedem
gpg --export --armor "$CHAVE" > "$SAIDA/chave.asc"
gpg --export "$CHAVE" > "$SAIDA/chave.gpg"

# ----- APT -----
cp "$PACOTES"/*.deb "$SAIDA/apt/pool/main/"
(
    cd "$SAIDA/apt"
    dpkg-scanpackages --multiversion pool > dists/stable/main/binary-amd64/Packages 2> /dev/null
    gzip -9 -k dists/stable/main/binary-amd64/Packages
    apt-ftparchive \
        -o APT::FTPArchive::Release::Origin="MAG82 para Linux" \
        -o APT::FTPArchive::Release::Label="MAG82 para Linux" \
        -o APT::FTPArchive::Release::Suite=stable \
        -o APT::FTPArchive::Release::Codename=stable \
        -o APT::FTPArchive::Release::Architectures=amd64 \
        -o APT::FTPArchive::Release::Components=main \
        release dists/stable > dists/stable/Release
    gpg --batch --yes --local-user "$CHAVE" --clearsign -o dists/stable/InRelease dists/stable/Release
    gpg --batch --yes --local-user "$CHAVE" --armor --detach-sign -o dists/stable/Release.gpg dists/stable/Release
)
cat > "$SAIDA/mag82.sources" <<FIM
Types: deb
URIs: $ENDERECO/apt
Suites: stable
Components: main
Architectures: amd64
Signed-By: /usr/share/keyrings/mag82.gpg
FIM

# ----- DNF -----
cp "$PACOTES"/*.rpm "$SAIDA/rpm/"
# os pacotes são assinados, e o índice do repositório também
rpm --define "_gpg_name $CHAVE" --define "__gpg $(command -v gpg)" --addsign "$SAIDA"/rpm/*.rpm > /dev/null
createrepo_c --quiet "$SAIDA/rpm"
gpg --batch --yes --local-user "$CHAVE" --armor --detach-sign "$SAIDA/rpm/repodata/repomd.xml"
cat > "$SAIDA/mag82.repo" <<FIM
[mag82]
name=MAG82 para Linux
baseurl=$ENDERECO/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=$ENDERECO/chave.asc
FIM

versoes="$(ls "$SAIDA"/apt/pool/main/*.deb | sed 's/.*mag82_\(.*\)_.*/\1/' | sort -V | paste -sd' ' -)"
cat > "$SAIDA/index.html" <<FIM
<!doctype html>
<html lang="pt-BR">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>MAG82 para Linux: repositório de pacotes</title>
<style>body{font-family:system-ui,sans-serif;max-width:46rem;margin:3rem auto;padding:0 1rem;line-height:1.5}pre{background:#f2f2f2;padding:1rem;overflow-x:auto;border-radius:6px}</style>
<h1>MAG82 para Linux</h1>
<p>Repositório de pacotes do configurador do teclado Avell Volcano's MAG82. Com ele adicionado, as
versões novas chegam pelas atualizações do sistema. O projeto fica em
<a href="https://github.com/julianol1berato/Avell-MAG">github.com/julianol1berato/Avell-MAG</a>.</p>
<h2>Ubuntu, Debian, Mint, Pop!_OS</h2>
<pre>sudo curl -fsSL -o /usr/share/keyrings/mag82.gpg $ENDERECO/chave.gpg
sudo curl -fsSL -o /etc/apt/sources.list.d/mag82.sources $ENDERECO/mag82.sources
sudo apt update &amp;&amp; sudo apt install mag82</pre>
<h2>Fedora</h2>
<pre>sudo curl -fsSL -o /etc/yum.repos.d/mag82.repo $ENDERECO/mag82.repo
sudo dnf install mag82</pre>
<p>Os pacotes e os índices são assinados. Impressão digital da chave:<br>
<code>$(gpg --fingerprint "$CHAVE" | sed -n 2p | sed 's/^ *//')</code></p>
<p>Versões disponíveis: $versoes</p>
</html>
FIM
echo "repositório montado em $SAIDA (versões: $versoes)"
