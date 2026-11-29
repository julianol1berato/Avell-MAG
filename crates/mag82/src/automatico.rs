//! Troca automática de perfil conforme o programa aberto: um vigia (`mag82 vigiar`, iniciado com
//! a sessão) põe o perfil da regra quando o programa abre e volta ao de antes quando fecha.
//! Conta o programa estar aberto, não a janela em foco: no Wayland não há forma geral de saber
//! qual janela está ativa. O vigia só fala com o teclado na troca e só roda com o recurso ligado.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::copia::Copia;
use crate::{Erro, Resultado, Teclado};

/// De quanto em quanto tempo o vigia confere os programas abertos.
pub const INTERVALO: Duration = Duration::from_secs(2);

/// Um programa e o perfil (a partir de 0) que o teclado usa enquanto ele está aberto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regra {
    /// Nome do programa como aparece em [`programas_abertos`], em minúsculas.
    pub programa: String,
    pub alvo: Alvo,
}

/// O que o teclado usa enquanto o programa da regra está aberto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alvo {
    /// Um dos perfis do teclado, a partir de 0.
    Perfil(u8),
    /// Uma configuração guardada em arquivo (das que `mag82 exportar` gera). O teclado só tem
    /// quatro perfis; com arquivos, cada programa pode ter a sua configuração. Ela é gravada no
    /// perfil reservado para isso ([`Ajustes::perfil_dos_arquivos`]).
    Arquivo(PathBuf),
}

impl Regra {
    /// O perfil em que o teclado fica com esta regra em vigor.
    pub fn perfil(&self, dos_arquivos: u8) -> u8 {
        match self.alvo {
            Alvo::Perfil(perfil) => perfil,
            Alvo::Arquivo(_) => dos_arquivos,
        }
    }
}

/// O perfil reservado às regras com arquivo quando o usuário não escolhe outro: o último.
pub const PERFIL_DOS_ARQUIVOS: u8 = 3;

/// As regras ficam em ordem de prioridade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ajustes {
    pub ligado: bool,
    pub regras: Vec<Regra>,
    /// O perfil (a partir de 0) onde as regras com arquivo gravam a configuração. O que houver
    /// nele é substituído.
    pub perfil_dos_arquivos: u8,
    /// A regra só vale enquanto a janela do programa está em foco, e não o tempo todo em que ele
    /// está aberto. Só funciona onde dá para saber a janela ativa (ver [`foco_disponivel`]).
    pub so_em_foco: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self { ligado: false, regras: Vec::new(), perfil_dos_arquivos: PERFIL_DOS_ARQUIVOS, so_em_foco: false }
    }
}

fn pasta_de_ajustes() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir)
}

fn erro_de_arquivo(o_que: &str, caminho: &Path, e: std::io::Error) -> Erro {
    Erro::Invalido(format!("não foi possível {o_que} {}: {e}", caminho.display()))
}

impl Ajustes {
    /// `$XDG_CONFIG_HOME/mag82/perfil-automatico`, ou `~/.config/mag82/perfil-automatico`.
    pub fn caminho() -> PathBuf {
        pasta_de_ajustes().join("mag82/perfil-automatico")
    }

    /// Sem arquivo, o recurso está desligado e sem regras.
    pub fn ler() -> Self {
        fs::read_to_string(Self::caminho()).map(|t| Self::de_texto(&t)).unwrap_or_default()
    }

    pub fn salvar(&self) -> Resultado<()> {
        let caminho = Self::caminho();
        if let Some(pasta) = caminho.parent() {
            fs::create_dir_all(pasta).map_err(|e| erro_de_arquivo("criar", pasta, e))?;
        }
        fs::write(&caminho, self.texto()).map_err(|e| erro_de_arquivo("salvar", &caminho, e))
    }

    pub fn de_texto(texto: &str) -> Self {
        let mut ajustes = Self::default();
        for linha in texto.lines().map(str::trim) {
            if let Some(valor) = linha.strip_prefix("ligado ") {
                ajustes.ligado = valor.trim() == "sim";
            } else if let Some(valor) = linha.strip_prefix("so-em-foco ") {
                ajustes.so_em_foco = valor.trim() == "sim";
            } else if let Some(resto) = linha.strip_prefix("regra ") {
                // o nome do programa vai até o fim da linha: pode ter espaços
                let Some((perfil, programa)) = resto.trim().split_once(' ') else { continue };
                let (Ok(perfil), programa) = (perfil.parse::<u8>(), programa.trim().to_lowercase()) else { continue };
                if perfil >= 1 && !programa.is_empty() {
                    ajustes.definir_regra(&programa, Alvo::Perfil(perfil - 1));
                }
            } else if let Some(resto) = linha.strip_prefix("arquivo ") {
                // "arquivo PROGRAMA => CAMINHO": os dois podem ter espaços
                let Some((programa, caminho)) = resto.split_once(" => ") else { continue };
                if !programa.trim().is_empty() && !caminho.trim().is_empty() {
                    ajustes.definir_regra(programa, Alvo::Arquivo(PathBuf::from(caminho.trim())));
                }
            } else if let Some(valor) = linha.strip_prefix("perfil-dos-arquivos ") {
                if let Some(perfil) = valor.trim().parse::<u8>().ok().filter(|p| *p >= 1) {
                    ajustes.perfil_dos_arquivos = perfil - 1;
                }
            }
        }
        ajustes
    }

    pub fn texto(&self) -> String {
        let mut s = String::from(
            "# Troca automática de perfil do MAG82, em ordem de prioridade:\n\
             # regra PERFIL PROGRAMA, ou arquivo PROGRAMA => CAMINHO\n",
        );
        s.push_str(if self.ligado { "ligado sim\n" } else { "ligado nao\n" });
        s.push_str(if self.so_em_foco { "so-em-foco sim\n" } else { "so-em-foco nao\n" });
        s.push_str(&format!("perfil-dos-arquivos {}\n", self.perfil_dos_arquivos + 1));
        for r in &self.regras {
            match &r.alvo {
                Alvo::Perfil(perfil) => s.push_str(&format!("regra {} {}\n", perfil + 1, r.programa)),
                Alvo::Arquivo(caminho) => s.push_str(&format!("arquivo {} => {}\n", r.programa, caminho.display())),
            }
        }
        s
    }

    /// Põe ou troca a regra do programa. Uma regra nova entra no fim da lista.
    pub fn definir_regra(&mut self, programa: &str, alvo: Alvo) {
        let programa = programa.trim().to_lowercase();
        match self.regras.iter_mut().find(|r| r.programa == programa) {
            Some(regra) => regra.alvo = alvo,
            None => self.regras.push(Regra { programa, alvo }),
        }
    }

    /// Verdadeiro se alguma regra usa arquivo, ou seja, se o perfil reservado está em uso.
    pub fn usa_arquivos(&self) -> bool {
        self.regras.iter().any(|r| matches!(r.alvo, Alvo::Arquivo(_)))
    }

    /// Devolve falso se não havia regra.
    pub fn remover_regra(&mut self, programa: &str) -> bool {
        let programa = programa.trim().to_lowercase();
        let antes = self.regras.len();
        self.regras.retain(|r| r.programa != programa);
        self.regras.len() != antes
    }
}

/// O fim de um caminho, de Linux ou de Windows (jogos pelo Wine ou Proton), em minúsculas.
fn nome_do_caminho(caminho: &str) -> Option<String> {
    let nome = caminho.rsplit(['/', '\\']).next()?.trim().to_lowercase();
    (!nome.is_empty()).then_some(nome)
}

/// Programas que só rodam outro: o nome que interessa é o do que eles estão rodando.
const INTERPRETADORES: [&str; 9] = ["python", "python3", "bash", "sh", "node", "perl", "ruby", "java", "wine"];

fn interpretador(nome: &str) -> bool {
    INTERPRETADORES.iter().any(|i| nome == *i || nome.strip_prefix(i).is_some_and(|resto| resto.starts_with(['.', '-', '6']) || resto.chars().all(|c| c.is_ascii_digit())))
}

/// Os nomes pelos quais um processo é conhecido, o do executável primeiro. Um jogo do Windows
/// (dentro do Wine) se distingue pelo `.exe` da linha de comando, e um script, pelo próprio nome.
/// A linha de comando sozinha não serve: navegadores reescrevem a deles numa frase inteira
/// ("chrome --type=renderer --lang=…"), e só o que vem antes do primeiro espaço é nome.
fn nomes_do_processo(pasta: &Path) -> Vec<String> {
    let executavel = fs::read_link(pasta.join("exe")).ok().and_then(|d| nome_do_caminho(&d.to_string_lossy().replace(" (deleted)", "")));
    let bruto = fs::read(pasta.join("cmdline")).unwrap_or_default();
    let argumentos: Vec<String> = bruto.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect();
    nomes_de(executavel, &argumentos)
}

fn nomes_de(executavel: Option<String>, argumentos: &[String]) -> Vec<String> {
    let primeiro = argumentos.first().map(String::as_str).unwrap_or_default();
    // um ".exe" pode ter espaço no nome; fora disso, o nome acaba no primeiro espaço
    let do_comando = match primeiro.to_lowercase().find(".exe") {
        Some(fim) => nome_do_caminho(&primeiro[..fim + 4]),
        None => nome_do_caminho(primeiro.split(' ').next().unwrap_or_default()),
    };
    let do_script = argumentos.iter().skip(1).find(|a| !a.starts_with('-')).and_then(|a| nome_do_caminho(a));
    let roda_outro = executavel.as_deref().is_some_and(interpretador);

    let mut nomes: Vec<String> = Vec::new();
    let windows = do_comando.clone().filter(|n| n.ends_with(".exe"));
    let script = do_script.filter(|_| roda_outro);
    for nome in [windows, script, executavel, do_comando].into_iter().flatten() {
        if !nomes.contains(&nome) {
            nomes.push(nome);
        }
    }
    nomes
}

fn processos_do_usuario() -> Vec<PathBuf> {
    // SAFETY: getuid não tem pré-condições e não falha.
    let eu = unsafe { libc::getuid() };
    let Ok(entradas) = fs::read_dir("/proc") else { return Vec::new() };
    entradas
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()))
        .filter(|e| e.metadata().is_ok_and(|m| m.uid() == eu))
        .map(|e| e.path())
        .collect()
}

/// Os programas do usuário que estão rodando agora, por todos os nomes de cada um.
pub fn programas_abertos() -> BTreeSet<String> {
    processos_do_usuario().iter().flat_map(|p| nomes_do_processo(p)).collect()
}

/// Verdadeiro para os serviços da sessão (systemd, portais, agentes do ambiente gráfico), que
/// ninguém escolheria numa regra: só atrapalham a lista.
fn servico_do_sistema(pasta: &Path, nome: &str) -> bool {
    let exe = fs::read_link(pasta.join("exe")).map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    nome.starts_with('(')
        || nome.starts_with('-')
        || ["/usr/libexec/", "/usr/lib/systemd/", "/lib/systemd/", "/usr/lib/x86_64-linux-gnu/", "/usr/lib64/"].iter().any(|p| exe.starts_with(p))
}

/// Os programas abertos, um nome por programa e sem os serviços do sistema, para o usuário
/// escolher numa lista. (Uma regra escrita à mão pode usar qualquer nome de [`programas_abertos`].)
pub fn programas_para_escolher() -> Vec<String> {
    let nomes: BTreeSet<String> = processos_do_usuario()
        .iter()
        .filter_map(|p| nomes_do_processo(p).into_iter().next().filter(|nome| !servico_do_sistema(p, nome)))
        .collect();
    nomes.into_iter().collect()
}

// ---------- janela em foco ----------

/// Verdadeiro se dá para saber qual janela está em foco: numa sessão X11, com o `xprop`
/// instalado. No Wayland não há forma geral de um programa perguntar isso.
pub fn foco_disponivel() -> bool {
    let wayland = std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s == "wayland");
    !wayland && std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty()) && xprop(&["-version"]).is_some()
}

fn xprop(args: &[&str]) -> Option<String> {
    let saida = std::process::Command::new("xprop").args(args).stderr(std::process::Stdio::null()).output().ok()?;
    saida.status.success().then(|| String::from_utf8_lossy(&saida.stdout).into_owned())
}

/// O número da janela ativa na resposta de `xprop -root _NET_ACTIVE_WINDOW`; 0 é "nenhuma".
fn janela_ativa(resposta: &str) -> Option<u64> {
    let hexa = resposta.split("0x").nth(1)?.split(|c: char| !c.is_ascii_hexdigit()).next()?;
    u64::from_str_radix(hexa, 16).ok()
}

/// O processo dono da janela, na resposta de `xprop -id … _NET_WM_PID`.
fn processo_da_janela(resposta: &str) -> Option<u32> {
    resposta.split('=').nth(1)?.trim().parse().ok()
}

/// Os nomes do programa cuja janela está em foco agora. Conjunto vazio se nenhuma janela está em
/// foco, ou se ela não diz de que processo é; `None` se não dá para saber (ver [`foco_disponivel`]).
pub fn programa_em_foco() -> Option<BTreeSet<String>> {
    if !foco_disponivel() {
        return None;
    }
    let janela = janela_ativa(&xprop(&["-root", "_NET_ACTIVE_WINDOW"])?)?;
    if janela == 0 {
        return Some(BTreeSet::new());
    }
    let processo = xprop(&["-id", &format!("{janela:#x}"), "_NET_WM_PID"]).and_then(|r| processo_da_janela(&r));
    Some(match processo {
        Some(pid) => nomes_do_processo(Path::new(&format!("/proc/{pid}"))).into_iter().collect(),
        None => BTreeSet::new(),
    })
}

/// Os programas que contam para as regras agora: o da janela em foco, se o usuário pediu assim e
/// dá para saber; senão, todos os abertos.
pub fn programas_que_contam(ajustes: &Ajustes) -> BTreeSet<String> {
    match ajustes.so_em_foco.then(programa_em_foco).flatten() {
        Some(em_foco) => em_foco,
        None => programas_abertos(),
    }
}

/// A regra que vale agora: a primeira da lista cujo programa está aberto.
pub fn regra_em_vigor<'a>(regras: &'a [Regra], abertos: &BTreeSet<String>) -> Option<&'a Regra> {
    regras.iter().find(|r| abertos.contains(&r.programa))
}

/// O que o vigia lembra de uma conferência para a outra.
#[derive(Debug, Default)]
pub struct Vigia {
    /// A regra que pôs o teclado no perfil em que ele está.
    em_vigor: Option<Regra>,
    /// O perfil que estava ativo antes de a primeira regra entrar em vigor.
    anterior: Option<u8>,
}

impl Vigia {
    /// Verdadeiro se a regra em vigor mudou desde a última decisão: só aí o teclado é consultado.
    pub fn mudou(&self, regras: &[Regra], abertos: &BTreeSet<String>) -> bool {
        regra_em_vigor(regras, abertos) != self.em_vigor.as_ref()
    }

    /// Devolve o perfil a pôr, se for o caso; `atual` é o perfil ativo no teclado. Quando o último
    /// programa da lista fecha, volta ao perfil de antes, mas só se o teclado ainda estiver no
    /// perfil que a regra pôs: se o usuário trocou à mão no meio, fica como ele deixou.
    pub fn decidir(&mut self, ajustes: &Ajustes, abertos: &BTreeSet<String>, atual: u8) -> Option<u8> {
        let dos_arquivos = ajustes.perfil_dos_arquivos;
        let nova = regra_em_vigor(&ajustes.regras, abertos).cloned();
        let antiga = std::mem::replace(&mut self.em_vigor, nova.clone());
        match (antiga, nova) {
            (None, Some(nova)) => {
                self.anterior = Some(atual);
                Some(nova.perfil(dos_arquivos)).filter(|p| *p != atual)
            }
            (Some(_), Some(nova)) => Some(nova.perfil(dos_arquivos)).filter(|p| *p != atual),
            (Some(antiga), None) => {
                self.anterior.take().filter(|volta| atual == antiga.perfil(dos_arquivos) && *volta != atual)
            }
            (None, None) => None,
        }
    }

    /// Devolve uma frase quando algo aconteceu. Sem teclado, não decide nada e tenta de novo na
    /// próxima conferência.
    pub fn conferir(&mut self, ajustes: &Ajustes) -> Option<String> {
        let abertos = programas_que_contam(ajustes);
        if !self.mudou(&ajustes.regras, &abertos) {
            return None;
        }
        let mut teclado = Teclado::abrir().ok()?;
        let (total, atual) = teclado.perfis().ok()?;
        let nova = regra_em_vigor(&ajustes.regras, &abertos).cloned();
        let motivo = match &nova {
            Some(regra) if ajustes.so_em_foco => format!("{} em foco", regra.programa),
            Some(regra) => format!("{} abriu", regra.programa),
            None if ajustes.so_em_foco => "nenhum programa da lista em foco".to_string(),
            None => "os programas da lista fecharam".to_string(),
        };
        let mut frases = Vec::new();
        let mut perfil = atual;
        if let Some(alvo) = self.decidir(ajustes, &abertos, atual) {
            if alvo >= total {
                return Some(format!("{motivo}, mas o teclado não tem o perfil {}", alvo + 1));
            }
            if let Err(erro) = teclado.definir_perfil(alvo) {
                return Some(format!("{motivo}, mas a troca de perfil falhou: {erro}"));
            }
            perfil = alvo;
            frases.push(format!("perfil {}", alvo + 1));
        }
        // a configuração do arquivo só é gravada com o teclado no perfil reservado a ela
        if let Some(Regra { alvo: Alvo::Arquivo(caminho), .. }) = &nova {
            if perfil == ajustes.perfil_dos_arquivos {
                frases.push(match aplicar_arquivo(&mut teclado, caminho) {
                    Ok(true) => format!("com a configuração de {}", nome_do_arquivo(caminho)),
                    Ok(false) => format!("que já estava com a configuração de {}", nome_do_arquivo(caminho)),
                    Err(erro) => format!("mas a configuração de {} não foi aplicada: {erro}", nome_do_arquivo(caminho)),
                });
            }
        }
        (!frases.is_empty()).then(|| format!("{motivo}: {}", frases.join(", ")))
    }

    /// Ao desligar o recurso com uma regra em vigor, devolve o teclado ao perfil de antes.
    fn encerrar(&mut self, dos_arquivos: u8) -> Option<String> {
        let regra = self.em_vigor.take()?;
        let volta = self.anterior.take()?;
        let mut teclado = Teclado::abrir().ok()?;
        let (_, atual) = teclado.perfis().ok()?;
        if atual != regra.perfil(dos_arquivos) || volta == atual {
            return None;
        }
        teclado.definir_perfil(volta).ok().map(|()| format!("troca automática desligada: perfil {}", volta + 1))
    }
}

fn nome_do_arquivo(caminho: &Path) -> String {
    caminho.file_name().map_or_else(|| caminho.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Lê a configuração de um arquivo, conferindo que ele serve para uma regra.
pub fn ler_arquivo(caminho: &Path) -> Resultado<Copia> {
    let texto = fs::read_to_string(caminho).map_err(|e| erro_de_arquivo("ler", caminho, e))?;
    let mut copia = Copia::de_texto(&texto)?;
    // as cores fixas valem em todos os perfis: uma regra não mexe nelas, ou ao fechar o programa
    // elas ficariam trocadas também nos outros perfis
    copia.cores_teclas = None;
    copia.cores_lateral = None;
    Ok(copia)
}

/// Grava no perfil ativo a configuração do arquivo. Devolve falso se o teclado já estava assim.
fn aplicar_arquivo(teclado: &mut Teclado, caminho: &Path) -> Resultado<bool> {
    Ok(!ler_arquivo(caminho)?.aplicar(teclado)?.vazio())
}

/// Garante um vigia só por usuário: a trava vale enquanto o arquivo devolvido existir.
fn trava_do_vigia() -> Option<fs::File> {
    use std::os::fd::AsRawFd;
    let pasta = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(pasta_de_ajustes);
    let arquivo = fs::OpenOptions::new().create(true).truncate(false).write(true).open(pasta.join("mag82-perfil-automatico.trava")).ok()?;
    // SAFETY: o descritor é válido e pertence a `arquivo`, que segue aberto com quem chamou.
    (unsafe { libc::flock(arquivo.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(arquivo)
}

/// `avisar` recebe uma frase a cada coisa que acontece. Com `uma_vez`, faz uma conferência só e
/// sai (para testes e para ver o que ele faria).
pub fn vigiar(uma_vez: bool, mut avisar: impl FnMut(&str)) -> Resultado<()> {
    let Some(_trava) = trava_do_vigia() else {
        avisar("já há um vigia rodando para este usuário");
        return Ok(());
    };
    let mut vigia = Vigia::default();
    let mut lido_em = None;
    let mut ajustes = Ajustes::default();
    loop {
        // os ajustes são relidos quando o arquivo muda: a interface não precisa avisar o vigia
        let mudou_em = fs::metadata(Ajustes::caminho()).and_then(|m| m.modified()).ok();
        if mudou_em != lido_em || lido_em.is_none() {
            ajustes = Ajustes::ler();
            lido_em = mudou_em;
        }
        if !ajustes.ligado {
            if let Some(frase) = vigia.encerrar(ajustes.perfil_dos_arquivos) {
                avisar(&frase);
            }
            avisar("a troca automática de perfil está desligada");
            return Ok(());
        }
        if let Some(frase) = vigia.conferir(&ajustes) {
            avisar(&frase);
        }
        if uma_vez {
            return Ok(());
        }
        std::thread::sleep(INTERVALO);
    }
}

// ---------- iniciar com a sessão ----------

/// O arquivo que faz o vigia iniciar com a sessão do usuário (padrão XDG de início automático).
pub fn caminho_do_inicio() -> PathBuf {
    pasta_de_ajustes().join("autostart/mag82-perfil-automatico.desktop")
}

/// Cria ou apaga o arquivo de início automático, que chama a linha de comando em `mag82`.
pub fn ligar(ligado: bool, mag82: &Path) -> Resultado<()> {
    let mut ajustes = Ajustes::ler();
    ajustes.ligado = ligado;
    ajustes.salvar()?;
    let inicio = caminho_do_inicio();
    if !ligado {
        return match fs::remove_file(&inicio) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(erro_de_arquivo("apagar", &inicio, e)),
            _ => Ok(()),
        };
    }
    if let Some(pasta) = inicio.parent() {
        fs::create_dir_all(pasta).map_err(|e| erro_de_arquivo("criar", pasta, e))?;
    }
    let texto = format!(
        "[Desktop Entry]\nType=Application\nName=MAG82: troca automática de perfil\n\
         Comment=Troca o perfil do teclado conforme o programa aberto\nExec=\"{}\" vigiar\nNoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n",
        mag82.display()
    );
    fs::write(&inicio, texto).map_err(|e| erro_de_arquivo("salvar", &inicio, e))
}

/// Põe o vigia para rodar agora, solto deste programa. Se já houver um, o novo sai sozinho.
pub fn iniciar_vigia(mag82: &Path) -> Resultado<()> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    Command::new(mag82)
        .arg("vigiar")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_| ())
        .map_err(|e| Erro::Invalido(format!("não foi possível iniciar o vigia ({}): {e}", mag82.display())))
}

/// Onde está a linha de comando `mag82`: ao lado deste executável, ou no caminho do sistema.
pub fn linha_de_comando() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|pasta| pasta.join("mag82")))
        .filter(|vizinho| vizinho.is_file())
        .unwrap_or_else(|| PathBuf::from("mag82"))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn regras() -> Vec<Regra> {
        vec![
            Regra { programa: "cs2".into(), alvo: Alvo::Perfil(1) },
            Regra { programa: "blender".into(), alvo: Alvo::Perfil(2) },
        ]
    }

    fn ajustes() -> Ajustes {
        Ajustes { ligado: true, regras: regras(), ..Ajustes::default() }
    }

    fn abertos(nomes: &[&str]) -> BTreeSet<String> {
        nomes.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn ajustes_vao_e_voltam() {
        let mut a = ajustes();
        a.definir_regra("Cities Skylines.exe", Alvo::Perfil(3));
        a.definir_regra("blender", Alvo::Arquivo("/home/eu/meus arquivos/blender.mag82".into()));
        a.perfil_dos_arquivos = 2;
        a.so_em_foco = true;
        assert_eq!(Ajustes::de_texto(&a.texto()), a);
        assert_eq!(a.regras[2].programa, "cities skylines.exe");
        assert!(a.usa_arquivos() && a.regras[1].perfil(a.perfil_dos_arquivos) == 2);
        a.definir_regra("CS2", Alvo::Perfil(0)); // troca o alvo, não duplica nem muda de lugar
        assert_eq!((a.regras.len(), &a.regras[0].alvo), (3, &Alvo::Perfil(0)));
        assert!(a.remover_regra("blender") && !a.remover_regra("blender"));
        assert_eq!(Ajustes::de_texto("qualquer coisa\nregra 0 x\nregra 9\nregra dois y"), Ajustes::default());
    }

    #[test]
    fn um_nome_por_programa() {
        let nomes = |exe: &str, args: &[&str]| nomes_de(nome_do_caminho(exe), &args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        // o navegador reescreve a linha de comando dos processos internos numa frase só
        let renderizador = "/opt/google/chrome/chrome --type=renderer --lang=pt-br --num-raster-threads=4";
        assert_eq!(nomes("/opt/google/chrome/chrome", &[renderizador]), ["chrome"]);
        assert_eq!(nomes("/opt/google/chrome/chrome", &["/opt/google/chrome/chrome", "https://exemplo"]), ["chrome"]);
        // jogo do Windows: o nome é o do .exe, mesmo com espaço, e o Wine continua valendo
        assert_eq!(nomes("/usr/bin/wine64-preloader", &[r"Z:\jogos\Cities Skylines.exe", "-janela"]), ["cities skylines.exe", "wine64-preloader"]);
        // programa em script: o nome é o do script, e o do interpretador continua valendo
        assert_eq!(nomes("/usr/bin/python3.13", &["/usr/bin/python3", "/usr/bin/terminator"]), ["terminator", "python3.13", "python3"]);
        assert_eq!(nomes("/usr/bin/bash", &["bash", "-c", "meu-jogo.sh"]), ["meu-jogo.sh", "bash"]);
        // um interpretador sem script (um terminal aberto) é só ele mesmo
        assert_eq!(nomes("/usr/bin/bash", &["bash"]), ["bash"]);
        // programa comum com argumentos não vira o nome do argumento
        assert_eq!(nomes("/usr/bin/mousepad", &["mousepad", "notas.txt"]), ["mousepad"]);
        assert!(interpretador("python3.13") && interpretador("wine64-preloader") && !interpretador("shotcut") && !interpretador("nodejs-app"));
    }

    #[test]
    fn nomes_de_linux_e_de_windows() {
        assert_eq!(nome_do_caminho("/usr/bin/Blender"), Some("blender".into()));
        assert_eq!(nome_do_caminho(r"Z:\jogos\Counter Strike\cs2.exe"), Some("cs2.exe".into()));
        assert_eq!(nome_do_caminho(""), None);
        // este teste é um programa do usuário rodando: ele mesmo aparece na lista
        assert!(!programas_abertos().is_empty() && !programas_para_escolher().is_empty());
    }

    #[test]
    fn abre_troca_fecha_volta() {
        let (a, mut v) = (ajustes(), Vigia::default());
        let r = &a.regras;
        assert!(!v.mudou(r, &abertos(&["firefox"])));
        // o jogo abre com o teclado no perfil 1 (índice 0): vai para o do jogo
        let com_jogo = abertos(&["firefox", "cs2"]);
        assert!(v.mudou(r, &com_jogo));
        assert_eq!(v.decidir(&a, &com_jogo, 0), Some(1));
        assert!(!v.mudou(r, &com_jogo));
        // abre o segundo da lista: o primeiro tem prioridade, nada muda
        assert!(!v.mudou(r, &abertos(&["cs2", "blender"])));
        // o jogo fecha com o outro ainda aberto: passa para o perfil do outro
        let so_blender = abertos(&["blender"]);
        assert_eq!(v.decidir(&a, &so_blender, 1), Some(2));
        // fecha tudo: volta ao perfil de antes de a primeira regra entrar
        assert_eq!(v.decidir(&a, &abertos(&[]), 2), Some(0));
        assert!(!v.mudou(r, &abertos(&[])));
    }

    #[test]
    fn respeita_a_troca_feita_a_mao() {
        let (a, mut v) = (ajustes(), Vigia::default());
        assert_eq!(v.decidir(&a, &abertos(&["cs2"]), 0), Some(1));
        // com o jogo aberto, o usuário foi à mão para o perfil 4: ao fechar, fica onde ele deixou
        assert_eq!(v.decidir(&a, &abertos(&[]), 3), None);
        // o teclado já estava no perfil do programa: não há o que trocar, nem para onde voltar
        assert_eq!(v.decidir(&a, &abertos(&["cs2"]), 1), None);
        assert_eq!(v.decidir(&a, &abertos(&[]), 1), None);
    }

    #[test]
    fn le_a_janela_em_foco_do_xprop() {
        assert_eq!(janela_ativa("_NET_ACTIVE_WINDOW(WINDOW): window id # 0x3000001, 0x0\n"), Some(0x3000001));
        assert_eq!(janela_ativa("_NET_ACTIVE_WINDOW(WINDOW): window id # 0x0\n"), Some(0));
        assert_eq!(janela_ativa("_NET_ACTIVE_WINDOW:  no such atom on any window.\n"), None);
        assert_eq!(processo_da_janela("_NET_WM_PID(CARDINAL) = 5936\n"), Some(5936));
        assert_eq!(processo_da_janela("_NET_WM_PID:  not found.\n"), None);
        // com o ajuste desligado, contam todos os programas abertos, haja ou não como saber o foco
        assert!(!programas_que_contam(&Ajustes::default()).is_empty());
    }

    #[test]
    fn regra_com_arquivo_usa_o_perfil_reservado() {
        let mut a = ajustes();
        a.definir_regra("jogo", Alvo::Arquivo("/tmp/jogo.mag82".into()));
        let mut v = Vigia::default();
        // o jogo abre com o teclado no perfil 1: vai para o perfil reservado aos arquivos (o 4)
        assert_eq!(v.decidir(&a, &abertos(&["jogo"]), 0), Some(PERFIL_DOS_ARQUIVOS));
        // fecha: volta ao de antes
        assert_eq!(v.decidir(&a, &abertos(&[]), PERFIL_DOS_ARQUIVOS), Some(0));
        // trocando o perfil reservado, a regra o acompanha
        a.perfil_dos_arquivos = 1;
        assert_eq!(v.decidir(&a, &abertos(&["jogo"]), 0), Some(1));
    }

    #[test]
    fn o_arquivo_de_uma_regra_nao_mexe_nas_cores_fixas() {
        let pasta = std::env::temp_dir().join(format!("mag82-regra-{}", std::process::id()));
        fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("jogo.mag82");
        fs::write(&arquivo, "mag82-configuracao 1\n[funcoes]\n0 1,14 a\n[cores-teclas]\n0,0 ff0000\n[cores-lateral]\n1 00ff00\n").unwrap();
        let copia = ler_arquivo(&arquivo).unwrap();
        assert!(copia.funcoes.is_some() && copia.cores_teclas.is_none() && copia.cores_lateral.is_none());
        fs::write(&arquivo, "isto não é uma configuração").unwrap();
        assert!(ler_arquivo(&arquivo).is_err() && ler_arquivo(&pasta.join("nao-existe.mag82")).is_err());
        fs::remove_dir_all(&pasta).ok();
    }
}
