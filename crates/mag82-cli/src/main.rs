//! Linha de comando do VOLCANOS MAG82.

use std::collections::BTreeMap;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use mag82::{Atuacao, Avancada, Campo, Erro, ModoSocd, Pos, Resultado, Rgb, Teclado};

#[derive(Parser)]
#[command(name = "mag82", about = "Controle do teclado VOLCANOS MAG82 no Linux", version)]
struct Args {
    /// Mostra os pacotes enviados e recebidos
    #[arg(short, long, global = true)]
    verboso: bool,
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Clone, Copy, ValueEnum)]
enum Chave {
    On,
    Off,
}

#[derive(Subcommand)]
enum AcaoAutomatica {
    /// Liga o recurso: o vigia começa agora e passa a iniciar com a sessão
    Ligar,
    /// Desliga o recurso: o vigia para e deixa de iniciar com a sessão
    Desligar,
    /// Põe ou troca a regra de um programa (ex.: mag82 automatico regra 2 cs2)
    ///
    /// No lugar do número do perfil pode ir um arquivo de configuração, dos que "mag82 exportar"
    /// gera (ex.: mag82 automatico regra cs2.mag82 cs2). Assim cada programa tem a sua
    /// configuração, sem o limite dos quatro perfis: ela é gravada no perfil reservado aos
    /// arquivos quando o programa abre. As cores fixas do arquivo não entram.
    Regra {
        /// Número do perfil, a partir de 1, ou o caminho de um arquivo de configuração
        alvo: String,
        /// Nome do programa, como em "mag82 automatico abertos"
        programa: Vec<String>,
    },
    /// Faz as regras valerem só com a janela do programa em foco (on), ou enquanto ele estiver aberto (off)
    ///
    /// Com on, o teclado volta ao perfil de antes quando você passa para outra janela. Só
    /// funciona em sessões X11, com o xprop instalado; no Wayland vale o programa aberto.
    Foco {
        #[arg(value_enum)]
        estado: Chave,
    },
    /// Mostra ou escolhe o perfil em que as regras com arquivo gravam a configuração
    ///
    /// O que houver nesse perfil é substituído. De fábrica é o último (4).
    PerfilDosArquivos {
        /// Número do perfil, a partir de 1
        perfil: Option<u8>,
    },
    /// Tira a regra de um programa
    Remover { programa: Vec<String> },
    /// Lista os programas abertos agora, com o nome a usar nas regras
    Abertos,
}

#[derive(Clone, Copy, ValueEnum)]
enum Socd {
    /// Vale a última tecla pressionada
    Ultima,
    /// A primeira tecla informada sempre vence
    Primeira,
    /// A segunda tecla informada sempre vence
    Segunda,
    /// Nenhuma das duas é enviada
    Neutro,
}

#[derive(Subcommand)]
enum Comando {
    /// Mostra os perfis, troca o ativo (ex.: perfil 2) ou renomeia (ex.: perfil 2 --nome Jogos)
    Perfil {
        /// Número do perfil, a partir de 1
        numero: Option<u8>,
        /// Novo nome para o perfil informado (não troca o perfil ativo)
        #[arg(long, requires = "numero")]
        nome: Option<String>,
    },
    /// Mostra os pares SOCD ou configura um (ex.: socd a d --modo neutro)
    Socd {
        /// As duas teclas opostas; para remover basta uma
        teclas: Vec<String>,
        #[arg(long, value_enum, default_value = "ultima")]
        modo: Socd,
        /// Remove o SOCD das teclas informadas e de seus pares
        #[arg(long)]
        remover: bool,
    },
    /// Mostra as teclas com DKS ou configura uma (ex.: dks caps --acao lshift:1-3 --acao w:4)
    ///
    /// O DKS aciona até quatro funções em momentos diferentes do curso da tecla:
    /// 1 = ao descer até o início, 2 = ao chegar ao fundo, 3 = ao sair do fundo,
    /// 4 = ao voltar ao início. "1-3" aciona no momento 1 e segura até o 3.
    Dks {
        /// Tecla física que recebe o DKS
        tecla: Option<String>,
        /// Função (só tecla comum) e momentos, até quatro vezes (ex.: --acao lshift:1-3 --acao w:2,4)
        #[arg(long = "acao", value_name = "FUNÇÃO:MOMENTOS")]
        acoes: Vec<String>,
        /// Ponto de início, em mm (de 0.1 a 3.3)
        #[arg(long, default_value_t = 1.5)]
        inicio: f32,
        /// Ponto do fundo, em mm (de 0.1 a 3.3)
        #[arg(long, default_value_t = 3.0)]
        fundo: f32,
        /// Remove o DKS da tecla
        #[arg(long)]
        remover: bool,
    },
    /// Dupla função: toque curto envia uma função, segurar envia outra (ex.: mt caps --toque esc --segura lctrl)
    Mt {
        /// Tecla física
        tecla: Option<String>,
        /// Função enviada no toque curto (só tecla comum)
        #[arg(long)]
        toque: Option<String>,
        /// Função enviada ao segurar (só tecla comum)
        #[arg(long)]
        segura: Option<String>,
        /// Tempo, em ms, que separa o toque do segurar (de 10 a 1000)
        #[arg(long, default_value_t = 200)]
        tempo: u16,
        /// Remove a dupla função da tecla
        #[arg(long)]
        remover: bool,
    },
    /// Contínuo: um toque deixa a função pressionada até o toque seguinte (ex.: tgl f8 --funcao w)
    Tgl {
        /// Tecla física
        tecla: Option<String>,
        /// Função que fica pressionada (só tecla comum)
        #[arg(long)]
        funcao: Option<String>,
        /// Tempo, em ms, que separa o toque do segurar (de 10 a 1000)
        #[arg(long, default_value_t = 200)]
        tempo: u16,
        /// Remove o acionamento contínuo da tecla
        #[arg(long)]
        remover: bool,
    },
    /// Multiponto: até três funções, cada uma a partir de uma profundidade (ex.: mpt w --acao w:0.5 --acao lshift:2.5)
    Mpt {
        /// Tecla física
        tecla: Option<String>,
        /// Função (só tecla comum) e profundidade em mm, até três vezes, da mais rasa à mais funda
        #[arg(long = "acao", value_name = "FUNÇÃO:MM")]
        acoes: Vec<String>,
        /// Remove o multiponto da tecla
        #[arg(long)]
        remover: bool,
    },
    /// Ao soltar: uma função ao pressionar e outra ao soltar (ex.: end q --pressionar q --soltar e)
    End {
        /// Tecla física
        tecla: Option<String>,
        /// Função enviada ao pressionar (só tecla comum)
        #[arg(long)]
        pressionar: Option<String>,
        /// Função enviada ao soltar (só tecla comum)
        #[arg(long)]
        soltar: Option<String>,
        /// Espera em ms entre soltar a tecla e enviar a função de soltar (de 0 a 50)
        #[arg(long, default_value_t = 0)]
        atraso: u16,
        /// Remove o acionamento ao soltar da tecla
        #[arg(long)]
        remover: bool,
    },
    /// RS: entre duas teclas vale a mais pressionada (ex.: rs a d); com --remover basta uma
    Rs {
        /// As duas teclas do par
        teclas: Vec<String>,
        /// Atraso em ms (de 0 a 50); o teclado guarda, mas não se mediu efeito nenhum dele no RS
        #[arg(long, default_value_t = 0)]
        atraso: u16,
        /// Remove o RS das teclas informadas e de seus pares
        #[arg(long)]
        remover: bool,
    },
    /// Mostra as macros ou grava uma (ex.: macro 1 --acoes "+lctrl c -lctrl")
    ///
    /// Nas ações, `+a` pressiona, `-a` solta, `a` faz as duas coisas e `50ms` é uma espera
    /// naquele ponto. Para usar a macro, ligue uma tecla a ela: mag82 remapear f9 macro1
    Macro {
        /// Número da macro, a partir de 1
        numero: Option<u8>,
        /// As ações, em um texto só (ex.: "+lshift 50ms a -lshift")
        #[arg(long)]
        acoes: Option<String>,
        /// Como a tecla dispara a macro
        #[arg(long, value_enum, default_value = "toque")]
        modo: ModoDaMacro,
        /// Quantas vezes a macro roda a cada disparo (de 1 a 9999)
        #[arg(long, default_value_t = 1)]
        repetir: u16,
        /// Apaga a macro
        #[arg(long)]
        apagar: bool,
    },
    /// Lista todas as teclas com função avançada (SOCD, RS, DKS, MPT, MT, TGL e END)
    Avancadas,
    /// Lista todas as funções que uma tecla pode enviar, com o nome usado em remapear e atalhos
    Funcoes,
    /// Salva num arquivo a configuração do perfil ativo: atuação, funções das teclas, atalhos
    /// com Fn, teclas avançadas, macros, luzes e cores fixas
    ///
    /// O arquivo é texto simples e pode ser editado. Sem o nome do arquivo, escreve na tela.
    /// O nome do perfil e a taxa de resposta não entram.
    Exportar {
        /// Onde salvar (ex.: meu-teclado.mag82)
        arquivo: Option<std::path::PathBuf>,
    },
    /// Grava no perfil ativo a configuração de um arquivo feito com "mag82 exportar"
    ///
    /// Só o que for diferente é gravado. Cada seção do arquivo vale por inteiro, e uma seção
    /// que não está no arquivo deixa aquela parte do teclado como está. Antes de gravar, a
    /// configuração atual é guardada num arquivo, para dar para voltar atrás.
    Importar {
        arquivo: std::path::PathBuf,
        /// Só mostra o que mudaria, sem gravar nada
        #[arg(long)]
        simular: bool,
    },
    /// Troca automática de perfil conforme o programa aberto: mostra, liga, desliga e edita as regras
    ///
    /// Com o recurso ligado, um vigia (mag82 vigiar) inicia com a sessão e confere a cada dois
    /// segundos quais programas estão abertos. Quando um programa da lista abre, o teclado vai
    /// para o perfil dele; quando fecha, volta ao perfil de antes. Vale a primeira regra da
    /// lista cujo programa está aberto. Sem argumentos, mostra a situação.
    Automatico {
        #[command(subcommand)]
        acao: Option<AcaoAutomatica>,
    },
    /// O vigia da troca automática de perfil; roda até o recurso ser desligado
    Vigiar {
        /// Faz uma conferência só, diz o que aconteceu e sai
        #[arg(long)]
        uma_vez: bool,
    },
    /// Lista as interfaces USB do teclado
    Info,
    /// Escreve a página de manual (man) do programa; usado no empacotamento
    #[command(hide = true)]
    Manual,
    /// Versão de firmware e recursos
    Dispositivo,
    /// Mostra ou altera a taxa de resposta (ex.: taxa 1000)
    Taxa { hz: Option<u32> },
    /// Mostra ou altera a iluminação das teclas ou, com --lateral, da faixa lateral
    Luz {
        /// Age na luz lateral do teclado em vez da luz das teclas
        #[arg(long)]
        lateral: bool,
        #[arg(long, conflicts_with = "desligar")]
        ligar: bool,
        #[arg(long)]
        desligar: bool,
        /// Efeito de luz: de 0 a 20 nas teclas, de 0 a 10 na lateral
        #[arg(long)]
        modo: Option<u8>,
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
        brilho: Option<u8>,
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
        velocidade: Option<u8>,
        /// Sentido do efeito (0 ou 1)
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=1))]
        direcao: Option<u8>,
        /// Cor da paleta usada pelo efeito, de 0 a 7
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=7))]
        cor: Option<u8>,
    },
    /// Mostra a paleta ou troca uma das cores (ex.: paleta 1 ff8800)
    Paleta {
        #[arg(value_parser = clap::value_parser!(u8).range(0..=7))]
        indice: Option<u8>,
        #[arg(value_parser = cor_hex)]
        cor: Option<Rgb>,
        /// Age na paleta da luz lateral em vez da paleta das teclas
        #[arg(long)]
        lateral: bool,
    },
    /// Cor fixa por tecla (ex.: cor w a s d --cor ff0000) ou por LED da lateral (ex.: cor --lateral 1 2 3 --cor ff0000)
    Cor {
        /// Nomes das teclas, 'todas' ou linha,coluna; com --lateral, números dos LEDs (a partir de 1) ou 'todos'
        teclas: Vec<String>,
        /// Age nos LEDs da faixa lateral em vez das teclas
        #[arg(long)]
        lateral: bool,
        #[arg(long, value_parser = cor_hex)]
        cor: Option<Rgb>,
        /// A tecla volta a seguir o efeito
        #[arg(long, conflicts_with = "cor")]
        limpar: bool,
    },
    /// Mostra os nomes das teclas, na disposição do teclado
    Teclas,
    /// Mostra ou altera o remapeamento (ex.: remapear caps lctrl)
    Remapear {
        /// Tecla física a alterar
        tecla: Option<String>,
        /// Nova função: nome de tecla ou código 0x....
        nova: Option<String>,
        /// Devolve a tecla à função de fábrica
        #[arg(long, conflicts_with = "nova")]
        padrao: bool,
    },
    /// Mostra os atalhos com a tecla Fn ou muda um (ex.: atalhos pgdn home)
    Atalhos {
        /// Tecla que, com Fn, dispara o atalho
        tecla: Option<String>,
        /// O que ela passa a fazer com Fn: nome de tecla ou código 0x....
        nova: Option<String>,
        /// Devolve o atalho ao que vem de fábrica
        #[arg(long, conflicts_with = "nova")]
        padrao: bool,
    },
    /// Mostra ou altera ponto de atuação e rapid trigger (valores em mm)
    Atuacao {
        /// Nomes das teclas (ex.: w a s d), 'todas' ou linha,coluna
        #[arg(required = true)]
        teclas: Vec<String>,
        /// Ponto de atuação
        #[arg(long)]
        ponto: Option<f64>,
        /// Ponto de soltura (padrão: igual ao ponto)
        #[arg(long)]
        soltar: Option<f64>,
        /// Liga ou desliga o rapid trigger
        #[arg(long)]
        rt: Option<Chave>,
        /// Curso até o rapid trigger começar a valer
        #[arg(long)]
        rt_inicio: Option<f64>,
        /// Sensibilidade do rapid trigger ao pressionar
        #[arg(long)]
        rt_press: Option<f64>,
        /// Sensibilidade do rapid trigger ao soltar
        #[arg(long)]
        rt_solta: Option<f64>,
        /// Zona morta no início do curso
        #[arg(long)]
        zona_topo: Option<f64>,
        /// Zona morta no fim do curso
        #[arg(long)]
        zona_fundo: Option<f64>,
    },
    /// Calibra as teclas: mede de novo o curso de cada uma (pressione todas até o fundo)
    Calibrar {
        /// Só tira o teclado do modo de calibração (use se ele ficou preso nesse modo)
        #[arg(long)]
        encerrar: bool,
    },
    /// Mostra o registro das calibrações (onde fica e o que foi gravado)
    Registro,
    /// Envia um pacote em hex e mostra a resposta (para exploração)
    Bruto { hex: String },
}

/// Ligado pelo Ctrl+C durante `mag82 calibrar`, para o laço sair e encerrar a calibração.
static INTERROMPIDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "C" fn ao_interromper(_: libc::c_int) {
    INTERROMPIDO.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn cor_hex(texto: &str) -> Result<Rgb, String> {
    Rgb::de_hex(texto).ok_or_else(|| format!("cor inválida: {texto} (use o formato ff8800)"))
}

/// Código de uma função dada pelo nome; a vaga livre (0) não é uma função.
fn funcao(nome: &str) -> Resultado<u16> {
    match mag82::codigo_tecla(nome).filter(|c| *c != 0) {
        Some(codigo) => Ok(codigo),
        None => invalido(format!("função desconhecida: {nome}  (veja os nomes com: mag82 teclas)")),
    }
}

/// A posição de uma tecla dada pelo nome; `None` se o comando veio sem tecla (só listar).
fn uma_tecla(mapa: &BTreeMap<Pos, String>, tecla: Option<String>) -> Resultado<Option<Pos>> {
    let Some(tecla) = tecla else { return Ok(None) };
    match selecionar(mapa, &[tecla])?[..] {
        [pos] => Ok(Some(pos)),
        _ => invalido("informe uma tecla por vez"),
    }
}

fn remover_do_tipo(t: &mut Teclado, pos: Pos, e_do_tipo: impl Fn(&Avancada) -> bool, nome: &str) -> Resultado<()> {
    if !e_do_tipo(&t.avancada(pos)?) {
        return invalido(format!("essa tecla não tem {nome}"));
    }
    t.remover_avancada(pos)
}

/// Descrição de uma função avançada, para as listagens. Os pares aparecem uma vez só.
fn descrever_avancada(a: &Avancada, pos: Pos, mapa: &BTreeMap<Pos, String>) -> Option<String> {
    let nome = |codigo: u16| if codigo == 0 { "nada".to_string() } else { mag82::nome_tecla(codigo) };
    let mm = |v: u16| format!("{:.2} mm", f32::from(v) / 1000.0);
    let outra = |par: &Pos| mapa.get(par).cloned().unwrap_or_else(|| "?".into());
    Some(match a {
        Avancada::Nenhuma => return None,
        Avancada::Socd { par, regra, .. } if pos < *par => {
            let modo = match ModoSocd::da_regra(*regra) {
                ModoSocd::UltimaVence => "vale a última pressionada".to_string(),
                ModoSocd::PrioridadeA => "a primeira tem prioridade".to_string(),
                ModoSocd::PrioridadeB => "a segunda tem prioridade".to_string(),
                ModoSocd::Neutro => "neutro (nenhuma é enviada)".to_string(),
            };
            format!("SOCD com {}: {modo}", outra(par))
        }
        Avancada::Rs { par, atraso, .. } if pos < *par => {
            format!("RS com {}: vale a mais pressionada (atraso {atraso} ms)", outra(par))
        }
        Avancada::Socd { .. } | Avancada::Rs { .. } => return None,
        Avancada::Dks(d) => format!(
            "DKS: início {}, fundo {}; {}",
            mm(d.inicio),
            mm(d.fundo),
            (0..4)
                .filter(|i| d.teclas[*i] != 0)
                .map(|i| format!("{} nos momentos {}", nome(d.teclas[i]), mag82::Dks::casas_em_texto(d.casas(i))))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Avancada::Mpt(m) => format!(
            "multiponto: {}",
            (0..3)
                .filter(|i| m.teclas[*i] != 0)
                .map(|i| format!("{} a partir de {}", nome(m.teclas[i]), mm(m.pontos[i])))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Avancada::Mt(m) => format!("dupla função: toque {}, segurar {} (a partir de {} ms)", nome(m.toque), nome(m.segura), m.tempo),
        Avancada::Tgl(g) => format!("contínuo: {} fica pressionada (toque até {} ms)", nome(g.tecla), g.tempo),
        Avancada::End(e) => format!(
            "ao soltar: {} ao pressionar, {} ao soltar (atraso {} ms)",
            nome(e.ao_pressionar),
            nome(e.ao_soltar),
            e.atraso
        ),
        Avancada::Outra(tipo) => format!("função avançada de tipo desconhecido ({tipo})"),
    })
}

fn listar_avancadas(
    t: &mut Teclado,
    mapa: &BTreeMap<Pos, String>,
    filtro: impl Fn(&Avancada) -> bool,
    vazio: &str,
) -> Resultado<()> {
    let mut achou = false;
    for (pos, nome) in mapa {
        let a = t.avancada(*pos)?;
        if !filtro(&a) {
            continue;
        }
        if let Some(texto) = descrever_avancada(&a, *pos, mapa) {
            achou = true;
            println!("{nome}: {texto}");
        }
    }
    if !achou {
        println!("{vazio}");
    }
    Ok(())
}

fn invalido<T>(mensagem: impl Into<String>) -> Resultado<T> {
    Err(Erro::Invalido(mensagem.into()))
}

/// Nome de cada tecla pelo layout de fábrica, para o nome não mudar depois de remapear.
fn mapa(t: &mut Teclado) -> Resultado<BTreeMap<Pos, String>> {
    Ok(t.layout(true)?.into_iter().filter(|(_, c)| *c != 0).map(|(p, c)| (p, mag82::nome_tecla(c))).collect())
}

/// Converte nomes ('w', 'esc', 'todas', '2,3') em posições.
fn selecionar(mapa: &BTreeMap<Pos, String>, pedidos: &[String]) -> Resultado<Vec<Pos>> {
    let mut posicoes = Vec::new();
    for pedido in pedidos {
        let chave = pedido.to_lowercase();
        if chave == "todas" {
            return Ok(mapa.keys().copied().collect());
        }
        if let Some((pos, _)) = mapa.iter().find(|(_, nome)| **nome == chave) {
            posicoes.push(*pos);
        } else if let Some((l, c)) = chave.split_once(',').and_then(|(l, c)| Some((l.parse().ok()?, c.parse().ok()?))) {
            if !mapa.contains_key(&(l, c)) {
                return invalido(format!("não existe tecla na posição {pedido}"));
            }
            posicoes.push((l, c));
        } else {
            return invalido(format!("tecla desconhecida: {pedido}  (veja os nomes com: mag82 teclas)"));
        }
    }
    Ok(posicoes)
}

fn mm(valor: u16) -> String {
    format!("{:.2}", f64::from(valor) / 1000.0)
}

fn executar(args: Args) -> Resultado<()> {
    if let Comando::Manual = args.comando {
        use clap::CommandFactory;
        let comando = Args::command();
        return clap_mangen::Man::new(comando)
            .render(&mut std::io::stdout())
            .map_err(|e| Erro::Invalido(format!("não foi possível escrever a página de manual: {e}")));
    }
    if let Comando::Funcoes = args.comando {
        let mut teclas = mag82::funcoes();
        teclas.retain(|(c, _)| *c != mag82::TECLA_FN);
        teclas.sort_by(|a, b| a.1.cmp(&b.1));
        println!("Teclas comuns (servem em remapear, atalhos, macros e teclas avançadas):");
        let nomes: Vec<String> = teclas.into_iter().map(|(_, n)| n).collect();
        for linha in nomes.chunks(12) {
            println!("  {}", linha.join("  "));
        }
        println!("\nTecla com modificadores (só em remapear e atalhos): junte com +, ex.: ctrl+c  ctrl+shift+esc  super+d");
        println!("\nFunções especiais (só em remapear e atalhos):");
        for e in mag82::ESPECIAIS.iter().filter(|e| e.codigo != 0 && e.familia != mag82::Familia::Reservada) {
            println!("  {:<38} {}", mag82::nome_tecla(e.codigo), e.nome);
        }
        return Ok(());
    }
    if let Comando::Vigiar { uma_vez } = args.comando {
        return mag82::automatico::vigiar(uma_vez, |frase| println!("{frase}"));
    }
    if let Comando::Automatico { acao } = args.comando {
        use mag82::automatico::{self, Ajustes};
        let mut ajustes = Ajustes::ler();
        match acao {
            Some(AcaoAutomatica::Abertos) => {
                for nome in automatico::programas_para_escolher() {
                    println!("{nome}");
                }
                return Ok(());
            }
            Some(AcaoAutomatica::Ligar) => {
                let mag82 = automatico::linha_de_comando();
                automatico::ligar(true, &mag82)?;
                automatico::iniciar_vigia(&mag82)?;
                ajustes.ligado = true;
            }
            Some(AcaoAutomatica::Desligar) => {
                automatico::ligar(false, &automatico::linha_de_comando())?;
                ajustes.ligado = false;
            }
            Some(AcaoAutomatica::Regra { alvo, programa }) => {
                let programa = programa.join(" ");
                if programa.trim().is_empty() {
                    return invalido("informe o perfil (ou o arquivo) e o programa, ex.: mag82 automatico regra 2 cs2");
                }
                let alvo = match alvo.parse::<u8>() {
                    Ok(0) => return invalido("os perfis são numerados a partir de 1"),
                    Ok(perfil) => automatico::Alvo::Perfil(perfil - 1),
                    Err(_) => {
                        // o arquivo é lido agora, para um engano aparecer já, e não quando o programa abrir
                        let caminho = std::fs::canonicalize(&alvo)
                            .map_err(|e| Erro::Invalido(format!("não foi possível abrir o arquivo {alvo}: {e}")))?;
                        automatico::ler_arquivo(&caminho)?;
                        automatico::Alvo::Arquivo(caminho)
                    }
                };
                ajustes.definir_regra(&programa, alvo);
                ajustes.salvar()?;
            }
            Some(AcaoAutomatica::PerfilDosArquivos { perfil: Some(perfil) }) => {
                if perfil == 0 {
                    return invalido("os perfis são numerados a partir de 1");
                }
                ajustes.perfil_dos_arquivos = perfil - 1;
                ajustes.salvar()?;
            }
            Some(AcaoAutomatica::PerfilDosArquivos { perfil: None }) => {}
            Some(AcaoAutomatica::Foco { estado }) => {
                ajustes.so_em_foco = matches!(estado, Chave::On);
                ajustes.salvar()?;
            }
            Some(AcaoAutomatica::Remover { programa }) => {
                let programa = programa.join(" ");
                if !ajustes.remover_regra(&programa) {
                    return invalido(format!("não há regra para o programa {programa}"));
                }
                ajustes.salvar()?;
            }
            None => {}
        }
        println!("troca automática de perfil: {}", if ajustes.ligado { "ligada" } else { "desligada" });
        match (ajustes.so_em_foco, automatico::foco_disponivel()) {
            (false, _) => println!("as regras valem enquanto o programa está aberto"),
            (true, true) => println!("as regras valem só com a janela do programa em foco"),
            (true, false) => println!(
                "as regras valem enquanto o programa está aberto: nesta sessão não dá para saber a janela em foco \
                 (é preciso X11 e o xprop)"
            ),
        }
        if ajustes.regras.is_empty() {
            println!("nenhuma regra (crie uma com: mag82 automatico regra PERFIL PROGRAMA)");
        }
        let abertos = automatico::programas_que_contam(&ajustes);
        let em_vigor = automatico::regra_em_vigor(&ajustes.regras, &abertos).cloned();
        if ajustes.usa_arquivos() {
            println!("perfil das regras com arquivo: {} (o que houver nele é substituído)", ajustes.perfil_dos_arquivos + 1);
        }
        for regra in &ajustes.regras {
            let estado = match (abertos.contains(&regra.programa), em_vigor.as_ref() == Some(regra)) {
                (true, true) if ajustes.so_em_foco => "  (em foco: é a regra em vigor)",
                (true, true) => "  (aberto: é a regra em vigor)",
                (true, false) => "  (aberto)",
                _ => "",
            };
            match &regra.alvo {
                automatico::Alvo::Perfil(perfil) => println!("perfil {}: {}{estado}", perfil + 1, regra.programa),
                automatico::Alvo::Arquivo(caminho) => println!("arquivo {}: {}{estado}", caminho.display(), regra.programa),
            }
        }
        return Ok(());
    }
    if let Comando::Registro = args.comando {
        let caminho = mag82::registro::Registro::caminho_padrao("calibracao.log");
        println!("arquivo: {}", caminho.display());
        match std::fs::read_to_string(&caminho) {
            Ok(texto) if !texto.trim().is_empty() => print!("{texto}"),
            _ => println!("(nenhuma calibração registrada ainda)"),
        }
        return Ok(());
    }
    if let Comando::Info = args.comando {
        let ifs = mag82::interfaces();
        if ifs.is_empty() {
            return Err(Erro::NaoEncontrado);
        }
        for (n, caminho) in ifs {
            let tipo = if n == mag82::CANAL { "comandos" } else { "outra" };
            println!("interface {n}: {}  [{tipo}]", caminho.display());
        }
        return Ok(());
    }

    let mut t = Teclado::abrir()?;
    t.verboso = args.verboso;
    match args.comando {
        Comando::Info | Comando::Registro | Comando::Manual | Comando::Funcoes => unreachable!(),
        Comando::Automatico { .. } | Comando::Vigiar { .. } => unreachable!(),
        Comando::Exportar { arquivo } => {
            let texto = mag82::copia::Copia::ler(&mut t)?.texto();
            match arquivo {
                Some(caminho) => {
                    std::fs::write(&caminho, texto)
                        .map_err(|e| Erro::Invalido(format!("não foi possível salvar {}: {e}", caminho.display())))?;
                    println!("configuração salva em {}", caminho.display());
                }
                None => print!("{texto}"),
            }
        }
        Comando::Importar { arquivo, simular } => {
            let texto = std::fs::read_to_string(&arquivo)
                .map_err(|e| Erro::Invalido(format!("não foi possível ler {}: {e}", arquivo.display())))?;
            let copia = mag82::copia::Copia::de_texto(&texto)?;
            let muda = copia.comparar(&mut t)?;
            if muda.vazio() {
                println!("o teclado já está igual ao arquivo: nada a gravar");
                return Ok(());
            }
            println!("{}:", if simular { "mudaria" } else { "muda" });
            for frase in muda.frases() {
                println!("  {frase}");
            }
            if !simular {
                let guardada = mag82::copia::Copia::guardar_a_atual(&mut t)?;
                println!("configuração anterior guardada em {}", guardada.display());
                copia.aplicar(&mut t)?;
                println!("configuração importada e conferida");
            }
        }
        Comando::Dispositivo => {
            let d = t.dispositivo()?;
            println!("protocolo:  {}", d.protocolo);
            println!("firmware:   {}", d.firmware);
            println!("pcb:        {}", d.pcb);
            println!("data:       {}", d.data_firmware);
            println!("switch:     {}", d.switches.join(", "));
            println!("conexão:    {}", d.conexoes.join(", "));
            println!("recursos:   {}", d.recursos.join(", "));
        }
        Comando::Taxa { hz } => {
            let (suportadas, _) = t.taxas()?;
            let nomes: Vec<String> = suportadas.iter().map(|c| mag82::nome_taxa(*c)).collect();
            println!("suportadas: {}", nomes.join(", "));
            if let Some(hz) = hz {
                let alvo = format!("{hz} Hz");
                match suportadas.iter().find(|c| mag82::nome_taxa(**c) == alvo) {
                    Some(codigo) => t.definir_taxa(*codigo)?,
                    None => return invalido(format!("taxa não suportada: {alvo}")),
                }
            }
            println!("atual:      {}", mag82::nome_taxa(t.taxas()?.1));
        }
        Comando::Luz { lateral, ligar, desligar, modo, brilho, velocidade, direcao, cor } => {
            let indice = if lateral { mag82::AREA_LATERAL } else { mag82::AREA_TECLAS };
            let Some(area) = t.areas_luz()?.into_iter().find(|a| a.indice == indice) else {
                return invalido("este teclado não tem luz lateral");
            };
            if modo.is_some_and(|m| m >= area.efeitos) {
                return invalido(format!("efeito inexistente: use de 0 a {}", area.efeitos - 1));
            }
            let mut luz = t.luz_de(indice)?;
            let antes = luz;
            if ligar || desligar {
                luz.ligada = ligar;
            }
            luz.modo = modo.unwrap_or(luz.modo);
            luz.brilho = brilho.unwrap_or(luz.brilho);
            luz.velocidade = velocidade.unwrap_or(luz.velocidade);
            luz.invertida = direcao.map_or(luz.invertida, |d| d == 1);
            luz.cor = cor.unwrap_or(luz.cor);
            if luz != antes {
                t.definir_luz_de(indice, area.efeitos, &luz)?;
                luz = t.luz_de(indice)?;
            }
            println!(
                "ligada: {}   modo: {} ({})   brilho: {}   velocidade: {}   direção: {}   cor da paleta: {}",
                if luz.ligada { "sim" } else { "não" },
                luz.modo,
                mag82::nome_efeito_de(indice, area.efeitos, luz.modo),
                luz.brilho,
                luz.velocidade,
                luz.invertida as u8,
                luz.cor
            );
        }
        Comando::Paleta { indice, cor, lateral } => {
            let area = if lateral { mag82::AREA_LATERAL } else { mag82::AREA_TECLAS };
            if lateral && !t.areas_luz()?.iter().any(|a| a.indice == area) {
                return invalido("este teclado não tem luz lateral");
            }
            let mut paleta = t.paleta_de(area)?;
            if let Some(i) = indice {
                let Some(cor) = cor else { return invalido("informe a cor, ex.: mag82 paleta 1 ff8800") };
                paleta.definir(i as usize, cor);
                t.definir_paleta_de(area, &paleta)?;
                paleta = t.paleta_de(area)?;
            }
            for i in 0..8 {
                println!("cor {i}: {}  {}", paleta.cor(i).hex(), paleta.cor(i).nome());
            }
        }
        Comando::Cor { teclas, lateral: true, cor, limpar } => {
            let Some(area) = t.areas_luz()?.into_iter().find(|a| a.indice == mag82::AREA_LATERAL) else {
                return invalido("este teclado não tem luz lateral");
            };
            let mut grade = t.grade_de(&area)?;
            if !teclas.is_empty() {
                if cor.is_none() && !limpar {
                    return invalido("informe --cor ff8800 ou --limpar");
                }
                let mut leds = Vec::new();
                for pedido in &teclas {
                    match pedido.parse::<usize>() {
                        _ if matches!(pedido.to_lowercase().as_str(), "todos" | "todas") => leds.extend(0..grade.leds()),
                        Ok(n) if (1..=grade.leds()).contains(&n) => leds.push(n - 1),
                        _ => return invalido(format!("LED inexistente: {pedido}  (use de 1 a {} ou 'todos')", grade.leds())),
                    }
                }
                for led in leds {
                    grade.definir_led(led, cor);
                }
                t.definir_grade_de(area.indice, &grade)?;
            }
            let fixos: Vec<_> = (0..grade.leds()).filter_map(|i| grade.fixa_do_led(i).map(|c| (i + 1, c))).collect();
            if fixos.is_empty() {
                println!("nenhum LED da lateral com cor fixa (todos seguem o efeito)");
            }
            for (n, c) in fixos {
                println!("LED {n:<6} {}", c.hex());
            }
        }
        Comando::Cor { teclas, lateral: false, cor, limpar } => {
            let mapa = mapa(&mut t)?;
            let mut grade = t.grade()?;
            if !teclas.is_empty() {
                if cor.is_none() && !limpar {
                    return invalido("informe --cor ff8800 ou --limpar");
                }
                for pos in selecionar(&mapa, &teclas)? {
                    grade.definir(pos, cor);
                }
                t.definir_grade(&grade)?;
            }
            let fixas: Vec<_> = mapa.iter().filter_map(|(p, n)| grade.fixa(*p).map(|c| (n, c))).collect();
            if fixas.is_empty() {
                println!("nenhuma tecla com cor fixa (todas seguem o efeito)");
            }
            for (nome, c) in fixas {
                println!("{nome:<10} {}", c.hex());
            }
        }
        Comando::Teclas => {
            let mapa = mapa(&mut t)?;
            for linha in 0..mag82::LINHAS {
                let nomes: Vec<&str> = mapa.iter().filter(|(p, _)| p.0 == linha).map(|(_, n)| n.as_str()).collect();
                println!("{}", nomes.join("  "));
            }
        }
        Comando::Remapear { tecla, nova, padrao } => {
            let mapa = mapa(&mut t)?;
            let fabrica = t.layout(true)?;
            let mut atual = t.layout(false)?;
            if let Some(tecla) = tecla {
                let posicoes = selecionar(&mapa, &[tecla])?;
                let [pos] = posicoes[..] else { return invalido("remapeie uma tecla por vez") };
                let codigo = if padrao {
                    fabrica[&pos]
                } else {
                    let Some(nova) = nova else {
                        return invalido("informe a nova função (ex.: mag82 remapear caps lctrl) ou --padrao");
                    };
                    match mag82::codigo_tecla(&nova) {
                        Some(c) => c,
                        None => return invalido(format!("função desconhecida: {nova}  (veja os nomes com: mag82 teclas)")),
                    }
                };
                atual.insert(pos, t.definir_funcao(pos, codigo)?);
            }
            let mudadas: Vec<_> = mapa.iter().filter(|(p, _)| atual[p] != fabrica[p]).collect();
            if mudadas.is_empty() {
                println!("nenhuma tecla remapeada");
            }
            for (pos, nome) in mudadas {
                println!("{nome:<10} -> {}", mag82::nome_tecla(atual[pos]));
            }
        }
        Comando::Atalhos { tecla, nova, padrao } => {
            let mapa = mapa(&mut t)?;
            let fabrica = t.layout_da_camada(mag82::CAMADA_FN, true)?;
            let mut atual = t.layout_da_camada(mag82::CAMADA_FN, false)?;
            if let Some(tecla) = tecla {
                let posicoes = selecionar(&mapa, &[tecla])?;
                let [pos] = posicoes[..] else { return invalido("mude um atalho por vez") };
                let codigo = if padrao {
                    fabrica[&pos]
                } else {
                    let Some(nova) = nova else {
                        return invalido("informe o que a tecla faz com Fn (ex.: mag82 atalhos pgdn home) ou --padrao");
                    };
                    match mag82::codigo_tecla(&nova) {
                        Some(c) => c,
                        None => return invalido(format!("função desconhecida: {nova}  (use um nome de tecla ou um código 0x....)")),
                    }
                };
                atual.insert(pos, t.definir_funcao_na_camada(mag82::CAMADA_FN, pos, codigo)?);
            }
            for (pos, nome) in &mapa {
                let codigo = atual[pos];
                if codigo == mag82::FUNCAO_PADRAO {
                    continue;
                }
                let descricao = match (mag82::especial(codigo), mag82::combinacao(codigo)) {
                    (Some(e), _) => e.nome.to_string(),
                    (None, Some((modificadores, tecla))) => format!("{} + {}", modificadores.join(" + "), mag82::nome_tecla(tecla)),
                    (None, None) => mag82::nome_tecla(codigo),
                };
                let marca = if fabrica[pos] == codigo { "" } else { "  (alterado)" };
                println!("fn + {nome:<10} {descricao}{marca}");
            }
        }
        Comando::Atuacao { teclas, ponto, soltar, rt, rt_inicio, rt_press, rt_solta, zona_topo, zona_fundo } => {
            let mapa = mapa(&mut t)?;
            let posicoes = selecionar(&mapa, &teclas)?;
            let soltar = soltar.or(ponto); // o teclado mantém os dois iguais por padrão
            let novos = [
                (Campo::Ponto, ponto),
                (Campo::Soltar, soltar),
                (Campo::RtInicio, rt_inicio),
                (Campo::RtPress, rt_press),
                (Campo::RtSolta, rt_solta),
                (Campo::ZonaTopo, zona_topo),
                (Campo::ZonaFundo, zona_fundo),
            ];
            let alterar = rt.is_some() || novos.iter().any(|(_, v)| v.is_some());
            println!("{:<10} {:<14} {:>6} {:>9} {:>9} {:>7} {:>8}", "tecla", "modo", "ponto", "RT press", "RT solta", "z.topo", "z.fundo");
            for pos in posicoes {
                let mut a: Atuacao = t.atuacao(pos)?;
                if alterar {
                    if let Some(chave) = rt {
                        a.definir_rapid_trigger(matches!(chave, Chave::On));
                    }
                    for (campo, valor) in novos {
                        if let Some(v) = valor {
                            if !(0.0..=65.0).contains(&v) {
                                return invalido(format!("{}: valor inválido", campo.titulo()));
                            }
                            a.definir_mm(campo, (v * 1000.0).round() as u16);
                        }
                    }
                    a = t.definir_atuacao(pos, &a)?;
                }
                println!(
                    "{:<10} {:<14} {:>6} {:>9} {:>9} {:>7} {:>8}",
                    mapa[&pos],
                    if a.rapid_trigger() { "rapid trigger" } else { "normal" },
                    mm(a.mm(Campo::Ponto)),
                    mm(a.mm(Campo::RtPress)),
                    mm(a.mm(Campo::RtSolta)),
                    mm(a.mm(Campo::ZonaTopo)),
                    mm(a.mm(Campo::ZonaFundo))
                );
            }
        }
        Comando::Perfil { numero, nome } => {
            let (total, _) = t.perfis()?;
            if let Some(n) = numero {
                if n == 0 || n > total {
                    return invalido(format!("perfil inexistente: use de 1 a {total}"));
                }
                match nome {
                    Some(nome) => t.definir_nome_perfil(n - 1, &nome)?,
                    None => t.definir_perfil(n - 1)?,
                }
            }
            let atual = t.perfis()?.1;
            for i in 0..total {
                let marca = if i == atual { "*" } else { " " };
                println!("{marca} {}: {}", i + 1, mag82::rotulo_perfil(i, &t.nome_perfil(i)?));
            }
        }
        Comando::Socd { teclas, modo, remover } => {
            let mapa = mapa(&mut t)?;
            let posicoes = selecionar(&mapa, &teclas)?;
            if remover {
                if posicoes.is_empty() {
                    return invalido("informe a tecla, ex.: mag82 socd a --remover");
                }
                for pos in posicoes {
                    if let Avancada::Socd { par, .. } = t.avancada(pos)? {
                        t.remover_avancada(par)?;
                    }
                    t.remover_avancada(pos)?;
                }
            } else if !posicoes.is_empty() {
                let [a, b] = posicoes[..] else { return invalido("informe exatamente duas teclas, ex.: mag82 socd a d") };
                let atual = t.layout(false)?;
                let modo = match modo {
                    Socd::Ultima => ModoSocd::UltimaVence,
                    Socd::Primeira => ModoSocd::PrioridadeA,
                    Socd::Segunda => ModoSocd::PrioridadeB,
                    Socd::Neutro => ModoSocd::Neutro,
                };
                t.definir_socd(a, b, atual[&a], atual[&b], modo)?;
            }
            let mut achou = false;
            for (pos, nome) in &mapa {
                if let Avancada::Socd { par, regra, .. } = t.avancada(*pos)? {
                    if *pos < par {
                        achou = true;
                        let outra = mapa.get(&par).map(String::as_str).unwrap_or("?");
                        let texto = match ModoSocd::da_regra(regra) {
                            ModoSocd::UltimaVence => "vale a última pressionada".to_string(),
                            ModoSocd::PrioridadeA => format!("{nome} tem prioridade"),
                            ModoSocd::PrioridadeB => format!("{outra} tem prioridade"),
                            ModoSocd::Neutro => "neutro (nenhuma é enviada)".to_string(),
                        };
                        println!("{nome} + {outra}: {texto}");
                    }
                }
            }
            if !achou {
                println!("nenhum par SOCD configurado");
            }
        }
        Comando::Dks { tecla, acoes, inicio, fundo, remover } => {
            let mapa = mapa(&mut t)?;
            if let Some(tecla) = tecla {
                let posicoes = selecionar(&mapa, &[tecla])?;
                let [pos] = posicoes[..] else { return invalido("o DKS é configurado em uma tecla por vez") };
                if remover {
                    if !matches!(t.avancada(pos)?, Avancada::Dks(_)) {
                        return invalido("essa tecla não tem DKS");
                    }
                    t.remover_avancada(pos)?;
                } else {
                    if acoes.is_empty() || acoes.len() > 4 {
                        return invalido("informe de uma a quatro ações, ex.: mag82 dks caps --acao lshift:1-3 --acao w:4");
                    }
                    let mm = |v: f32| (v * 1000.0).round().clamp(0.0, 65535.0) as u16;
                    let mut dks = mag82::Dks { inicio: mm(inicio), fundo: mm(fundo), ..Default::default() };
                    for (i, acao) in acoes.iter().enumerate() {
                        let Some((funcao, momentos)) = acao.rsplit_once(':') else {
                            return invalido(format!("ação sem momentos: {acao}  (ex.: lshift:1-3)"));
                        };
                        let Some(codigo) = mag82::codigo_tecla(funcao).filter(|c| *c != 0) else {
                            return invalido(format!("função desconhecida: {funcao}  (veja os nomes com: mag82 teclas)"));
                        };
                        let Some(casas) = mag82::Dks::casas_de_texto(momentos) else {
                            return invalido(format!("momentos inválidos: {momentos}  (use 1 a 4, ex.: 1  1-3  2,4)"));
                        };
                        dks.teclas[i] = codigo;
                        dks.definir_casas(i, casas);
                    }
                    t.definir_dks(pos, &dks)?;
                }
            }
            let mut achou = false;
            for (pos, nome) in &mapa {
                if let Avancada::Dks(dks) = t.avancada(*pos)? {
                    achou = true;
                    println!(
                        "{nome}: início {:.2} mm, fundo {:.2} mm",
                        f32::from(dks.inicio) / 1000.0,
                        f32::from(dks.fundo) / 1000.0
                    );
                    for i in (0..4).filter(|i| dks.teclas[*i] != 0) {
                        println!("  {:<10} momentos {}", mag82::nome_tecla(dks.teclas[i]), mag82::Dks::casas_em_texto(dks.casas(i)));
                    }
                }
            }
            if !achou {
                println!("nenhuma tecla com DKS");
            }
        }
        Comando::Mt { tecla, toque, segura, tempo, remover } => {
            let mapa = mapa(&mut t)?;
            if let Some(pos) = uma_tecla(&mapa, tecla)? {
                if remover {
                    remover_do_tipo(&mut t, pos, |a| matches!(a, Avancada::Mt(_)), "dupla função")?;
                } else {
                    let (Some(toque), Some(segura)) = (toque, segura) else {
                        return invalido("informe as duas funções, ex.: mag82 mt caps --toque esc --segura lctrl");
                    };
                    t.definir_mt(pos, &mag82::Mt { toque: funcao(&toque)?, segura: funcao(&segura)?, tempo })?;
                }
            }
            listar_avancadas(&mut t, &mapa, |a| matches!(a, Avancada::Mt(_)), "nenhuma tecla com dupla função")?;
        }
        Comando::Tgl { tecla, funcao: qual, tempo, remover } => {
            let mapa = mapa(&mut t)?;
            if let Some(pos) = uma_tecla(&mapa, tecla)? {
                if remover {
                    remover_do_tipo(&mut t, pos, |a| matches!(a, Avancada::Tgl(_)), "acionamento contínuo")?;
                } else {
                    let Some(qual) = qual else { return invalido("informe a função, ex.: mag82 tgl f8 --funcao w") };
                    t.definir_tgl(pos, &mag82::Tgl { tecla: funcao(&qual)?, tempo })?;
                }
            }
            listar_avancadas(&mut t, &mapa, |a| matches!(a, Avancada::Tgl(_)), "nenhuma tecla com acionamento contínuo")?;
        }
        Comando::Mpt { tecla, acoes, remover } => {
            let mapa = mapa(&mut t)?;
            if let Some(pos) = uma_tecla(&mapa, tecla)? {
                if remover {
                    remover_do_tipo(&mut t, pos, |a| matches!(a, Avancada::Mpt(_)), "multiponto")?;
                } else {
                    if acoes.is_empty() || acoes.len() > 3 {
                        return invalido("informe de uma a três ações, ex.: mag82 mpt w --acao w:0.5 --acao lshift:2.5");
                    }
                    let mut mpt = mag82::Mpt::default();
                    for (i, acao) in acoes.iter().enumerate() {
                        let Some((qual, mm)) = acao.rsplit_once(':') else {
                            return invalido(format!("ação sem profundidade: {acao}  (ex.: lshift:2.5)"));
                        };
                        let Ok(mm) = mm.parse::<f32>() else { return invalido(format!("profundidade inválida: {mm}")) };
                        mpt.teclas[i] = funcao(qual)?;
                        mpt.pontos[i] = (mm * 1000.0).round().clamp(0.0, 65535.0) as u16;
                    }
                    // vagas livres ficam depois da última usada, cada uma um pouco mais funda
                    for i in acoes.len()..3 {
                        mpt.pontos[i] = mpt.pontos[i - 1].saturating_add(100).min(mag82::DKS_MAX);
                    }
                    t.definir_mpt(pos, &mpt)?;
                }
            }
            listar_avancadas(&mut t, &mapa, |a| matches!(a, Avancada::Mpt(_)), "nenhuma tecla com multiponto")?;
        }
        Comando::End { tecla, pressionar, soltar, atraso, remover } => {
            let mapa = mapa(&mut t)?;
            if let Some(pos) = uma_tecla(&mapa, tecla)? {
                if remover {
                    remover_do_tipo(&mut t, pos, |a| matches!(a, Avancada::End(_)), "acionamento ao soltar")?;
                } else {
                    if pressionar.is_none() && soltar.is_none() {
                        return invalido("informe ao menos uma função, ex.: mag82 end q --pressionar q --soltar e");
                    }
                    let codigo = |texto: Option<String>| texto.map_or(Ok(0), |f| funcao(&f));
                    t.definir_end(pos, &mag82::End { ao_pressionar: codigo(pressionar)?, ao_soltar: codigo(soltar)?, atraso })?;
                }
            }
            listar_avancadas(&mut t, &mapa, |a| matches!(a, Avancada::End(_)), "nenhuma tecla com acionamento ao soltar")?;
        }
        Comando::Rs { teclas, atraso, remover } => {
            let mapa = mapa(&mut t)?;
            let posicoes = selecionar(&mapa, &teclas)?;
            if remover {
                if posicoes.is_empty() {
                    return invalido("informe a tecla, ex.: mag82 rs a --remover");
                }
                for pos in posicoes {
                    if let Avancada::Rs { par, .. } = t.avancada(pos)? {
                        t.remover_avancada(par)?;
                        t.remover_avancada(pos)?;
                    }
                }
            } else if !posicoes.is_empty() {
                let [a, b] = posicoes[..] else { return invalido("informe exatamente duas teclas, ex.: mag82 rs a d") };
                let atual = t.layout(false)?;
                t.definir_rs(a, b, atual[&a], atual[&b], atraso)?;
            }
            listar_avancadas(&mut t, &mapa, |a| matches!(a, Avancada::Rs { .. }), "nenhum par RS configurado")?;
        }
        Comando::Macro { numero, acoes, modo, repetir, apagar } => {
            let (total, _) = t.espaco_de_macros()?;
            let total = total.min(mag82::MACROS_MAX);
            if let Some(numero) = numero {
                if numero == 0 || numero > total {
                    return invalido(format!("este teclado tem as macros de 1 a {total}"));
                }
                if apagar {
                    t.apagar_macro(numero - 1)?;
                } else if let Some(acoes) = acoes {
                    let acoes = mag82::Macro::acoes_de_texto(&acoes)?;
                    if acoes.is_empty() {
                        return invalido("a macro precisa de pelo menos uma ação; para apagar use --apagar");
                    }
                    let modo = mag82::ModoMacro::TODOS[modo as usize];
                    t.definir_macro(numero - 1, &mag82::Macro { valida: true, modo, repeticoes: repetir, acoes })?;
                }
            }
            let mut achou = false;
            for indice in 0..total {
                let m = t.macro_gravada(indice)?;
                if !m.valida && numero != Some(indice + 1) {
                    continue;
                }
                achou = true;
                if m.valida {
                    println!("macro {}: {}", indice + 1, m.em_texto());
                    println!("    {}, {} vez(es)", m.modo.descricao(), m.repeticoes);
                } else {
                    println!("macro {}: vazia", indice + 1);
                }
            }
            if !achou {
                println!("nenhuma macro gravada (o teclado guarda {total})");
            }
        }
        Comando::Avancadas => {
            let mapa = mapa(&mut t)?;
            listar_avancadas(&mut t, &mapa, |_| true, "nenhuma tecla com função avançada")?;
        }
        Comando::Calibrar { encerrar: true } => {
            t.encerrar_calibracao()?;
            println!("calibração encerrada");
        }
        Comando::Calibrar { encerrar: false } => {
            let mapa = mapa(&mut t)?;
            println!("O teclado vai entrar em modo de calibração: as teclas acendem em vermelho e NÃO digitam.");
            println!("Pressione cada tecla até o fundo, uma vez; ela fica verde quando é calibrada.");
            println!("A calibração termina sozinha quando todas estiverem calibradas, ou depois de 20 s sem");
            println!("nenhuma tecla nova. Ctrl+C também encerra. Se ficar presa: mag82 calibrar --encerrar");
            let firmware = t.dispositivo()?.firmware;
            let ler = |t: &mut Teclado| -> Resultado<Vec<(Pos, bool)>> {
                mapa.keys().map(|pos| Ok((*pos, t.atuacao(*pos)?.calibrada()))).collect()
            };
            // SAFETY: o tratador só grava num booleano atômico.
            unsafe {
                libc::signal(libc::SIGINT, ao_interromper as extern "C" fn(libc::c_int) as libc::sighandler_t);
                libc::signal(libc::SIGTERM, ao_interromper as extern "C" fn(libc::c_int) as libc::sighandler_t);
            }
            t.iniciar_calibracao()?;
            let caminho = mag82::registro::Registro::caminho_padrao("calibracao.log");
            let mut sessao = None;
            let resultado = (|| -> Resultado<()> {
                let s = sessao.insert(mag82::registro::SessaoCalibracao::nova(
                    &caminho,
                    "linha de comando",
                    &firmware,
                    mapa.clone(),
                    &ler(&mut t)?,
                ));
                let (mut feitas, mut parado) = (usize::MAX, std::time::Instant::now());
                loop {
                    let (agora, total) = s.contagem();
                    if agora != feitas {
                        (feitas, parado) = (agora, std::time::Instant::now());
                        println!("{agora} de {total} teclas calibradas");
                    }
                    let interrompido = INTERROMPIDO.load(std::sync::atomic::Ordering::SeqCst);
                    if agora == total || interrompido || parado.elapsed() > std::time::Duration::from_secs(20) {
                        return Ok(());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    s.atualizar(&ler(&mut t)?);
                }
            })();
            // sai do modo de calibração mesmo se a leitura falhou no meio
            let encerrado = t.encerrar_calibracao();
            if let Some(mut s) = sessao {
                if let Err(e) = resultado.as_ref().and(encerrado.as_ref()) {
                    s.erro(&e.to_string());
                }
                let depois = ler(&mut t).ok();
                let resumo = s.encerrar(depois.as_deref());
                println!("calibração encerrada: {}", resumo.texto());
                if let Some(arquivo) = resumo.registro {
                    println!("registro: {}", arquivo.display());
                }
            }
            encerrado?;
            resultado?;
        }
        Comando::Bruto { hex } => {
            let limpo: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
            if limpo.is_empty() || !limpo.len().is_multiple_of(2) || !limpo.is_ascii() {
                return invalido("informe os bytes em hex, ex.: 0101");
            }
            let dados: Option<Vec<u8>> =
                (0..limpo.len()).step_by(2).map(|i| u8::from_str_radix(&limpo[i..i + 2], 16).ok()).collect();
            let Some(dados) = dados else { return invalido("hex inválido") };
            println!("{}", mag82::hexa(&t.comando(&dados)?));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, ValueEnum)]
enum ModoDaMacro {
    /// Um toque roda; tocar de novo enquanto roda não faz nada
    Toque,
    /// Um toque roda; tocar de novo recomeça
    ToqueRecomeca,
    /// Um toque roda; tocar de novo para na hora
    ToquePara,
    /// Um toque roda; tocar de novo para ao fim da rodada
    ToqueTermina,
    /// Roda enquanto a tecla está pressionada, até as repetições; soltar para na hora
    Segurar,
    /// Roda enquanto a tecla está pressionada, até as repetições; soltar termina a rodada
    SegurarTermina,
}

fn main() -> ExitCode {
    // `mag82 ... | head`: encerra em silêncio quando o leitor fecha, em vez de entrar em pânico
    // SAFETY: troca só o tratamento de SIGPIPE, antes de qualquer outra thread existir.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    match executar(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
