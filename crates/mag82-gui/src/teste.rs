//! Autoteste (variável `MAG82_TESTE=prefixo`): exercita as ações da interface com gravações
//! reversíveis no teclado, salva uma imagem de cada tela em `prefixo-<tela>.png` e encerra.

use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;
use mag82::{Campo, Pos};

use crate::teclas::Modo;
use crate::ui::Ui;

const W: Pos = (2, 2);
const A: Pos = (3, 1);
const S: Pos = (3, 2);
const D: Pos = (3, 3);

pub fn iniciar(ui: Rc<Ui>, prefixo: String) {
    glib::spawn_future_local(async move {
        pausa(1200).await;
        ocioso(&ui).await;
        if ui.d.borrow().is_some() {
            exercitar(&ui, &prefixo).await;
            ui.mudar_modo(Modo::Atuacao);
            ui.selecionar(&[W, A, S, D]);
            for modo in Modo::TODOS {
                ui.mudar_modo(modo);
                fotografar(&ui, &prefixo, "teclas", &format!("teclas-{}", modo.nome())).await;
            }
            ui.mudar_modo(Modo::Atuacao);
        } else {
            println!("sem teclado: só a tela de espera");
        }
        fotografar(&ui, &prefixo, "luz", "luz").await;
        ui.luz.aba_lateral.set_active(true);
        fotografar(&ui, &prefixo, "luz", "luz-lateral").await;
        ui.luz.ap_cor_led.grab_focus();
        fotografar(&ui, &prefixo, "luz", "luz-fim").await;
        ui.luz.pagina.scroll_to_top();
        ui.luz.aba_teclas.set_active(true);
        fotografar(&ui, &prefixo, "disp", "disp").await;
        ui.mostrar_sobre();
        fotografar(&ui, &prefixo, "disp", "sobre").await;
        if let Some(dialogo) = ui.janela.visible_dialog() {
            dialogo.force_close();
        }
        pausa(300).await;
        // o diálogo de calibração é só aberto e fotografado: iniciar exige alguém apertando as teclas
        ui.abrir_calibracao();
        fotografar(&ui, &prefixo, "disp", "calibracao").await;
        ui.fechar_calibracao();
        pausa(400).await;
        println!("diálogo de calibração aberto e fechado sem iniciar: ativa={}", ui.cal.ativa.get());
        redimensionar(&ui, &prefixo).await;
        ui.janela.close();
    });
}

async fn pausa(ms: u64) {
    glib::timeout_future(Duration::from_millis(ms)).await;
}

/// Espera a fila do teclado esvaziar.
async fn ocioso(ui: &Rc<Ui>) {
    loop {
        pausa(40).await;
        if ui.ocupado.get() == 0 && !ui.conectando.get() {
            return;
        }
    }
}

async fn fotografar(ui: &Rc<Ui>, prefixo: &str, pagina: &str, nome: &str) {
    ui.pilha.set_visible_child_name(pagina);
    ui.limpar_aviso(); // as imagens mostram a tela, não o aviso do passo anterior
    pausa(700).await;
    quadro(ui, &format!("{prefixo}-{nome}.png"));
}

/// Salva a janela como está neste instante, sem esperar nada.
fn quadro(ui: &Rc<Ui>, caminho: &str) {
    let (larg, alt) = (ui.janela.width(), ui.janela.height());
    let snapshot = gtk::Snapshot::new();
    gtk::WidgetPaintable::new(Some(&ui.janela)).snapshot(&snapshot, f64::from(larg), f64::from(alt));
    let renderizador = ui.janela.native().and_then(|n| n.renderer());
    if let (Some(no), Some(r)) = (snapshot.to_node(), renderizador) {
        let area = gtk::graphene::Rect::new(0.0, 0.0, larg as f32, alt as f32);
        if let Err(e) = r.render_texture(&no, Some(&area)).save_to_png(caminho) {
            eprintln!("falha ao salvar imagem: {e}");
        }
    } else {
        eprintln!("imagem {caminho} não foi gerada: a janela não tinha o que desenhar");
    }
}

/// Põe na tecla selecionada a função `codigo`, pela lista e pelos modificadores da tela.
async fn mostrar_e_aplicar(ui: &Rc<Ui>, codigo: u16) {
    let t = &ui.tec;
    let achou = crate::teclas::mostrar_funcao(&t.funcao, &t.fun_mods, &t.funcoes, codigo);
    ui.aplicar_funcao(!achou);
    ocioso(ui).await;
}

/// Fotografa o conteúdo de um menu aberto: ele fica numa superfície à parte e não sai na imagem
/// da janela.
async fn fotografar_menu(ui: &Rc<Ui>, menu: &gtk::MenuButton, prefixo: &str, nome: &str) {
    menu.popup();
    pausa(600).await;
    let conteudo = menu.popover().map(|p| p.upcast::<gtk::Widget>());
    let renderizador = menu.popover().and_then(|p| p.native()).and_then(|n| n.renderer()).or_else(|| ui.janela.native().and_then(|n| n.renderer()));
    if let (Some(conteudo), Some(r)) = (conteudo, renderizador) {
        let (larg, alt) = (conteudo.width(), conteudo.height());
        let snapshot = gtk::Snapshot::new();
        gtk::WidgetPaintable::new(Some(&conteudo)).snapshot(&snapshot, f64::from(larg), f64::from(alt));
        if let Some(no) = snapshot.to_node() {
            let area = gtk::graphene::Rect::new(0.0, 0.0, larg as f32, alt as f32);
            if let Err(e) = r.render_texture(&no, Some(&area)).save_to_png(format!("{prefixo}-{nome}.png")) {
                eprintln!("falha ao salvar imagem: {e}");
            }
        }
    }
    menu.popdown();
    pausa(300).await;
}

/// Fotografa as telas em vários tamanhos de janela, do mínimo ao maximizado.
async fn redimensionar(ui: &Rc<Ui>, prefixo: &str) {
    use crate::ui::{ALTURA_MIN, LARGURA_MIN};
    ui.avisar("Redimensionando"); // tira da frente o aviso de erro do passo anterior
    pausa(3500).await;
    let tamanhos = [(LARGURA_MIN, ALTURA_MIN), (LARGURA_MIN, 900), (1024, 800), (1280, 800), (1500, 1000)];
    for (largura, altura) in tamanhos {
        ui.janela.set_default_size(largura, altura);
        pausa(500).await;
        let nome = format!("r{largura}x{altura}");
        println!("janela pedida {largura}x{altura}: ficou {}x{}", ui.janela.width(), ui.janela.height());
        for (i, modo) in [Modo::Atuacao, Modo::Remapear, Modo::Cor, Modo::Socd, Modo::Avancada].into_iter().enumerate() {
            // todos os modos no menor tamanho; nos outros, só a atuação (o painel mais cheio)
            if i == 0 || (largura, altura) == (LARGURA_MIN, ALTURA_MIN) {
                ui.mudar_modo(modo);
                fotografar(ui, prefixo, "teclas", &format!("{nome}-{}", modo.nome())).await;
            }
        }
        ui.mudar_modo(Modo::Atuacao);
        fotografar(ui, prefixo, "luz", &format!("{nome}-luz")).await;
        if (largura, altura) == (LARGURA_MIN, ALTURA_MIN) {
            ui.luz.aba_lateral.set_active(true);
            ui.luz.ap_cor_led.grab_focus();
            fotografar(ui, prefixo, "luz", &format!("{nome}-luz-fim")).await;
            ui.luz.pagina.scroll_to_top();
            ui.luz.aba_teclas.set_active(true);
        }
        fotografar(ui, prefixo, "disp", &format!("{nome}-disp")).await;
    }
    ui.janela.maximize();
    pausa(800).await;
    println!("maximizada: {}x{}", ui.janela.width(), ui.janela.height());
    fotografar(ui, prefixo, "teclas", "rmax-atuacao").await;
    fotografar(ui, prefixo, "luz", "rmax-luz").await;
    fotografar(ui, prefixo, "disp", "rmax-disp").await;
    ui.janela.unmaximize();
    pausa(500).await;
}

/// Resumo do que o autoteste altera, para conferir no fim que tudo voltou ao que era.
fn retrato(ui: &Ui) -> String {
    let dados = ui.d.borrow();
    let d = dados.as_ref().unwrap();
    let fixas: Vec<_> = d.nomes.keys().filter_map(|p| d.grade.fixa(*p).map(|c| (*p, c))).collect();
    let lateral = d.lateral.as_ref().map(|l| {
        let fixos: Vec<_> = (0..l.grade.leds()).filter_map(|i| l.grade.fixa_do_led(i).map(|c| (i, c))).collect();
        (l.luz, fixos)
    });
    format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {}", d.atuacao, d.atual, d.fn_atual, d.avancada, fixas, d.luz, lateral, d.perfil_atual)
}

async fn exercitar(ui: &Rc<Ui>, prefixo: &str) {
    let t = &ui.tec;
    let lido = |p: Pos, c: Campo| ui.d.borrow().as_ref().unwrap().atuacao[&p].mm(c);
    let subtitulo = |c: Campo| t.campo(c).subtitle().map(|s| s.to_string()).unwrap_or_default();
    let antes = retrato(ui);

    // ----- atuação em uma tecla -----
    ui.selecionar(&[W]);
    t.campo(Campo::Ponto).set_value(1.5);
    t.rt.set_active(true);
    println!("RT ligado libera os campos de RT: {}", t.campo(Campo::RtPress).is_sensitive());
    ui.aplicar_atuacao();
    ocioso(ui).await;
    let rt = ui.d.borrow().as_ref().unwrap().atuacao[&W].rapid_trigger();
    println!("atuação W: rt={rt} ponto={}", lido(W, Campo::Ponto));
    t.campo(Campo::Ponto).set_value(2.0);
    t.rt.set_active(false);
    println!("RT desligado bloqueia os campos de RT: {}", !t.campo(Campo::RtPress).is_sensitive());
    ui.aplicar_atuacao();
    ocioso(ui).await;

    // ----- lote: W fica com RT ao pressionar diferente; editar só o ponto em W+A não iguala o resto -----
    t.campo(Campo::RtPress).set_value(0.5);
    ui.aplicar_atuacao();
    ocioso(ui).await;
    ui.selecionar(&[W, A]);
    println!("lote, aviso de misto: {:?}", subtitulo(Campo::RtPress));
    t.campo(Campo::Ponto).set_value(1.2);
    println!("lote, aviso de editado: {:?}", subtitulo(Campo::Ponto));
    ui.aplicar_atuacao();
    ocioso(ui).await;
    println!(
        "lote: ponto W={} A={}  rt_press W={} A={}",
        lido(W, Campo::Ponto),
        lido(A, Campo::Ponto),
        lido(W, Campo::RtPress),
        lido(A, Campo::RtPress)
    );
    // repetir o último ajuste (ponto em 1,2 mm) numa tecla que não estava selecionada
    let outra: Pos = (2, 1);
    let ponto_da_outra = lido(outra, Campo::Ponto);
    ui.selecionar(&[outra]);
    let na_tela = t.campo(Campo::Ponto).value();
    ui.aplicar_atuacao();
    ocioso(ui).await;
    let sem_editar = lido(outra, Campo::Ponto);
    let oferece = t.repetir_atu.is_visible() && t.repetir_atu.tooltip_text().is_some_and(|d| d.contains("Ponto de atuação 1,20 mm"));
    ui.repetir_atuacao();
    ocioso(ui).await;
    println!(
        "repetir o ajuste: a tela mostra o valor da tecla={} aplicar sem editar não muda={} botão oferece={oferece} depois de repetir={}",
        (na_tela * 1000.0).round() as u16 == ponto_da_outra,
        sem_editar == ponto_da_outra,
        lido(outra, Campo::Ponto)
    );
    fotografar(ui, prefixo, "teclas", "teclas-repetir-ajuste").await;
    t.campo(Campo::Ponto).set_value(f64::from(ponto_da_outra) / 1000.0);
    ui.aplicar_atuacao();
    ocioso(ui).await;
    ui.selecionar(&[W, A]);
    t.campo(Campo::ZonaTopo).set_value(3.4);
    t.campo(Campo::ZonaFundo).set_value(3.4);
    ui.aplicar_atuacao();
    ocioso(ui).await;
    println!("zonas recusadas: topo W={} A={}", lido(W, Campo::ZonaTopo), lido(A, Campo::ZonaTopo));
    t.campo(Campo::ZonaTopo).set_value(0.2);
    t.campo(Campo::ZonaFundo).set_value(0.2);
    t.campo(Campo::Ponto).set_value(2.0);
    ui.aplicar_atuacao();
    ocioso(ui).await;
    ui.selecionar(&[W]);
    t.campo(Campo::RtPress).set_value(0.3);
    ui.aplicar_atuacao();
    ocioso(ui).await;

    // ----- curso ao vivo: liga a chave e espera uma leitura com alguma tecla afundada -----
    ui.marcar(false);
    // em silêncio: o autoteste não mexe na preferência guardada de quem o roda
    ui.silencioso(|| ui.curso.ligado.set_active(false));
    ui.silencioso(|| ui.curso.ligado.set_active(true));
    let mut visto = None;
    for _ in 0..60 {
        pausa(50).await;
        // o simulado afunda a tecla W devagar; no teclado de verdade ninguém está apertando
        if let Some(lido) = ui.curso.mais_afundada().filter(|(_, c)| *c > 1500) {
            visto = Some(lido);
            break;
        }
    }
    println!("curso ao vivo: tecla afundada vista={:?}", visto.map(|(p, _)| p));
    let texto = ui.curso.texto();
    println!(
        "curso ao vivo, legenda: zonas mortas em mm={} trecho={}",
        texto.contains("os primeiros 0,20 mm e os últimos 0,20 mm"),
        texto.contains("antes do ponto de atuação") || texto.contains("atuada") || texto.contains("zona morta do")
    );
    fotografar(ui, prefixo, "teclas", "teclas-curso").await;
    // com MAG82_TESTE_QUADROS=N, salva N quadros seguidos do curso ao vivo, para a animação do README
    if let Some(quantos) = std::env::var("MAG82_TESTE_QUADROS").ok().and_then(|n| n.parse::<u32>().ok()) {
        for i in 0..quantos {
            pausa(50).await;
            quadro(ui, &format!("{prefixo}-quadro-{i:03}.png"));
        }
    }
    ui.silencioso(|| ui.curso.ligado.set_active(false));
    ui.selecionar(&[W]);

    // ----- predefinição: preenche e marca como editado, sem gravar -----
    ui.usar_predef(0);
    println!(
        "predefinição Competitivo: ponto na tela={:.2} rt={} editados={} gravado no teclado={}",
        t.campo(Campo::Ponto).value(),
        t.rt.is_active(),
        t.tocados.borrow().len(),
        lido(W, Campo::Ponto)
    );
    // trocar de predefinição não deixa sobra da anterior, e a zona morta mostra o valor da tecla
    t.campo(Campo::ZonaTopo).set_value(0.35);
    ui.usar_predef(1);
    println!(
        "depois de Digitação: rt ao pressionar na tela={:.2} rt={} zona do topo na tela={:.2} (na tecla={}) zonas marcadas={}",
        t.campo(Campo::RtPress).value(),
        t.rt.is_active(),
        t.campo(Campo::ZonaTopo).value(),
        lido(W, Campo::ZonaTopo),
        t.tocados.borrow().iter().any(|c| matches!(c, Campo::ZonaTopo | Campo::ZonaFundo))
    );
    ui.marcar(false);
    println!("limpar a seleção descarta as edições: {}", t.tocados.borrow().is_empty());

    // ----- cor -----
    ui.mudar_modo(Modo::Cor);
    ui.selecionar(&[W]);
    ui.aplicar_cor(false);
    ocioso(ui).await;
    println!("cor W: {:?}", ui.d.borrow().as_ref().unwrap().grade.fixa(W));
    ui.aplicar_cor(true);
    ocioso(ui).await;
    println!("cor W removida: {:?}", ui.d.borrow().as_ref().unwrap().grade.fixa(W));

    // ----- remapear: uma tecla por vez -----
    ui.mudar_modo(Modo::Remapear);
    t.botoes.borrow()[&A].set_active(true);
    println!("remapear aceita só uma tecla: {:?}", ui.selecionadas());
    ui.selecionar(&[W]);
    let tecla_a = t.funcoes.iter().position(|(c, _)| *c == 0x04).unwrap();
    t.funcao.set_selected(tecla_a as u32);
    ui.aplicar_funcao(false);
    ocioso(ui).await;
    println!("função W: {}", mag82::nome_tecla(ui.d.borrow().as_ref().unwrap().atual[&W]));
    // a tecla remapeada fica marcada em todos os modos, não só em Funções
    println!("W remapeada, dica da tecla: {:?}", t.botoes.borrow()[&W].tooltip_text().map(|d| d.contains("Remapeada para A")));
    // função com desenho (calculadora no Insert, volume no End): o desenho aparece na tecla.
    // Guarda o que as duas teclas faziam antes, para devolver igual: o usuário pode tê-las mudado.
    let antes_das_duas: Vec<(Pos, u16)> =
        [(1, 14), (2, 14)].into_iter().map(|pos| (pos, ui.d.borrow().as_ref().unwrap().atual[&pos])).collect();
    for (pos, codigo) in [((1, 14), 0x2192u16), ((2, 14), 0x20E9)] {
        ui.selecionar(&[pos]);
        let posicao = t.funcoes.iter().position(|(c, _)| *c == codigo).unwrap();
        t.funcao.set_selected(posicao as u32);
        ui.aplicar_funcao(false);
        ocioso(ui).await;
    }
    println!(
        "desenhos das funções: calculadora={:?} volume={:?} tecla comum={:?}",
        crate::util::icone_da_funcao(0x2192),
        crate::util::icone_da_funcao(0x20E9),
        crate::util::icone_da_funcao(0x04)
    );
    fotografar(ui, prefixo, "teclas", "teclas-remapeada-em-funcoes").await;
    ui.mudar_modo(Modo::Atuacao);
    ui.selecionar(&[]);
    fotografar(ui, prefixo, "teclas", "teclas-remapeada-em-atuacao").await;
    ui.mudar_modo(Modo::Remapear);
    for (pos, codigo) in antes_das_duas {
        ui.selecionar(&[pos]);
        match crate::teclas::mostrar_funcao(&t.funcao, &t.fun_mods, &t.funcoes, codigo) {
            true => ui.aplicar_funcao(false),
            // função que a lista não oferece: sobra o padrão de fábrica
            false => ui.aplicar_funcao(true),
        }
        ocioso(ui).await;
    }
    ui.selecionar(&[W]);
    ui.aplicar_funcao(true);
    ocioso(ui).await;
    // tecla com modificadores montada na tela: C com Ctrl e Shift no lugar do W
    let antes_do_w = ui.d.borrow().as_ref().unwrap().atual[&W];
    ui.selecionar(&[W]);
    t.funcao.set_selected(t.funcoes.iter().position(|(c, _)| *c == 0x06).unwrap() as u32);
    t.fun_mods.marcar(&["Ctrl", "Shift"]);
    fotografar(ui, prefixo, "teclas", "teclas-com-modificadores").await;
    ui.aplicar_funcao(false);
    ocioso(ui).await;
    let gravado = ui.d.borrow().as_ref().unwrap().atual[&W];
    // escolher uma função que não é tecla comum apaga a linha e desmarca os modificadores
    t.funcao.set_selected(t.funcoes.iter().position(|(c, _)| *c == 0x20E9).unwrap() as u32);
    let apagada = !t.fun_mods.linha.is_sensitive() && t.fun_mods.codigo(0x06) == 0x06;
    // de volta à tecla, a tela mostra a combinação que está gravada
    ui.selecionar(&[]);
    ui.selecionar(&[W]);
    println!(
        "combinação no W: gravado={gravado:#06x} ({}) linha apagada com multimídia={apagada} relida na tela={:#06x}",
        mag82::nome_tecla(gravado),
        t.fun_mods.codigo(t.funcoes[t.funcao.selected() as usize].0)
    );
    mostrar_e_aplicar(ui, antes_do_w).await;
    println!("função W restaurada: {}", mag82::nome_tecla(ui.d.borrow().as_ref().unwrap().atual[&W]));

    // ----- atalho de Fn numa tecla que não tem (Q): cria, confere no teclado e desfaz -----
    const Q: Pos = (2, 1);
    ui.mudar_modo(Modo::Fn);
    let atalhos = ui.d.borrow().as_ref().unwrap().fn_atual.values().filter(|c| **c != mag82::FUNCAO_PADRAO).count();
    println!("atalhos de Fn lidos do teclado: {atalhos}");
    ui.selecionar(&[Q]);
    let volume = t.fn_opcoes.iter().position(|(c, _)| *c == 0x20E9).unwrap();
    t.fn_funcao.set_selected(volume as u32);
    ui.aplicar_fn(false);
    ocioso(ui).await;
    ui.pedir_bruto(
        false,
        |t| Ok((t.layout_da_camada(mag82::CAMADA_FN, false)?[&Q], t.layout(false)?[&Q])),
        |_, r| println!("Fn+Q no teclado (camada Fn, camada base): {:x?}", r.ok()),
    );
    ocioso(ui).await;
    ui.aplicar_fn(true);
    ocioso(ui).await;
    println!("Fn+Q restaurado: {:#x}", ui.d.borrow().as_ref().unwrap().fn_atual[&Q]);

    // ----- SOCD: duas teclas; a terceira tira a mais antiga -----
    ui.mudar_modo(Modo::Socd);
    for pos in [A, D] {
        t.botoes.borrow()[&pos].set_active(true);
    }
    println!("SOCD aceita só duas teclas: {:?}", ui.selecionadas());
    t.socd_modo.set_selected(3);
    ui.aplicar_socd();
    ocioso(ui).await;
    println!("socd A: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&A]);
    ui.remover_socd();
    ocioso(ui).await;
    println!("socd removido: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&D]);
    // RS: a última opção da lista do modo Pares
    t.socd_modo.set_selected(4);
    ui.aplicar_socd();
    ocioso(ui).await;
    println!("rs A: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&A]);
    // remapear uma tecla do par RS: o par passa a guardar a função nova (A vira W: 0x04 -> 0x1a)
    ui.mudar_modo(Modo::Remapear);
    ui.selecionar(&[A]);
    let tecla_w = t.funcoes.iter().position(|(c, _)| *c == 0x1a).unwrap();
    t.funcao.set_selected(tecla_w as u32);
    ui.aplicar_funcao(false);
    ocioso(ui).await;
    ui.pedir_bruto(
        false,
        |t| Ok((t.avancada(A)?, t.avancada(D)?)),
        |_, r| println!("rs com A remapeada, lido do teclado: {:?}", r.ok()),
    );
    ocioso(ui).await;
    println!("rs com A remapeada, na tela: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&A]);
    // função especial numa tecla de par RS é recusada antes de gravar
    let volume = t.funcoes.iter().position(|(c, _)| *c == 0x20E9).unwrap();
    t.funcao.set_selected(volume as u32);
    ui.aplicar_funcao(false);
    ocioso(ui).await;
    println!("rs: A depois de tentar multimídia envia {:#06x}", ui.d.borrow().as_ref().unwrap().atual[&A]);
    ui.aplicar_funcao(true);
    ocioso(ui).await;
    println!("rs com A restaurada: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&A]);
    ui.mudar_modo(Modo::Socd);
    ui.selecionar(&[A, D]);
    ui.remover_socd();
    ocioso(ui).await;
    println!("rs removido: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&D]);
    ui.marcar(false);

    // ----- predefinições: escolhem as teclas e montam a tela, sem gravar nada -----
    let gravadas = retrato(ui);
    ui.mudar_modo(Modo::Socd);
    ui.selecionar(&[]);
    fotografar(ui, prefixo, "teclas", "predefinicoes-de-par").await;
    fotografar_menu(ui, &t.predefs_par, prefixo, "menu-de-pares").await;
    for (i, predef) in crate::teclas::PREDEFS_DE_PAR.iter().enumerate() {
        ui.usar_predef_de_par(i);
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        let teclas: Vec<u16> = ui.selecionadas().iter().map(|p| d.fabrica[p]).collect();
        println!(
            "predefinição de par {i}: teclas certas={} modo={} dá para aplicar={}",
            teclas == [predef.teclas.0, predef.teclas.1],
            t.socd_modo.selected(),
            t.ap_socd.is_sensitive()
        );
    }
    fotografar(ui, prefixo, "teclas", "predefinicao-de-par-montada").await;
    ui.mudar_modo(Modo::Avancada);
    ui.selecionar(&[]);
    fotografar(ui, prefixo, "teclas", "predefinicoes-avancadas").await;
    fotografar_menu(ui, &ui.av.predefs, prefixo, "menu-de-avancadas").await;
    for (i, predef) in crate::avancadas::PREDEFS.iter().enumerate() {
        ui.usar_predef_avancada(i);
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        let teclas: Vec<u16> = ui.selecionadas().iter().map(|p| d.fabrica[p]).collect();
        println!("predefinição avançada {i}: tecla certa={} montada igual={}", teclas == [predef.tecla], ui.av.montada() == predef.avancada);
    }
    fotografar(ui, prefixo, "teclas", "predefinicao-avancada-montada").await;
    println!("predefinições: nada gravado={}", gravadas == retrato(ui));
    ui.selecionar(&[]);

    // ----- DKS: monta no painel, grava, confere e remove -----
    const INSERT: Pos = (1, 14);
    ui.mudar_modo(Modo::Avancada);
    ui.selecionar(&[INSERT]);
    let mut dks = mag82::Dks { teclas: [0xe1, 0x1a, 0, 0], inicio: 1200, ..Default::default() };
    dks.definir_casas(0, mag82::Dks::casas_de_texto("1-3").unwrap());
    dks.definir_casas(1, mag82::Dks::casas_de_texto("4").unwrap());
    ui.av.mostrar(&mag82::Avancada::Dks(dks));
    ui.aplicar_avancada();
    ocioso(ui).await;
    let gravado = ui.d.borrow().as_ref().unwrap().avancada[&INSERT];
    println!("dks Insert: gravado igual ao montado={}", gravado == mag82::Avancada::Dks(dks));
    fotografar(ui, prefixo, "teclas", "teclas-dks-aplicado").await;
    ui.remover_avancada();
    ocioso(ui).await;
    println!("dks removido: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&INSERT]);

    // ----- os outros tipos de uma tecla só: cada um é montado, gravado, conferido e removido -----
    for (nome, avancada) in [
        ("mt", mag82::Avancada::Mt(mag82::Mt { toque: 0x29, segura: 0xe0, tempo: 250 })),
        ("tgl", mag82::Avancada::Tgl(mag82::Tgl { tecla: 0x1a, tempo: 200 })),
        ("mpt", mag82::Avancada::Mpt(mag82::Mpt { teclas: [0x04, 0x05, 0], pontos: [500, 1500, 2500] })),
        ("end", mag82::Avancada::End(mag82::End { ao_pressionar: 0x14, ao_soltar: 0x08, atraso: 5 })),
    ] {
        ui.av.mostrar(&avancada);
        ui.aplicar_avancada();
        ocioso(ui).await;
        let gravada = ui.d.borrow().as_ref().unwrap().avancada[&INSERT];
        println!("{nome} Insert: gravado igual ao montado={}", gravada == avancada);
        fotografar(ui, prefixo, "teclas", &format!("teclas-{nome}-aplicado")).await;
        ui.remover_avancada();
        ocioso(ui).await;
    }
    println!("avançadas removidas: {:?}", ui.d.borrow().as_ref().unwrap().avancada[&INSERT]);

    // ----- o que as listas oferecem é o que o teclado aceita: cada função oferecida é gravada em
    //       cada tipo, e nenhuma função especial do catálogo passa em nenhum deles -----
    let oferecidas: Vec<u16> = ui.av.opcoes.iter().map(|(c, _)| *c).filter(|c| *c != 0).collect();
    let total = oferecidas.len();
    ui.pedir_bruto(
        false,
        move |t| {
            let tipos = |c: u16| {
                [
                    mag82::Avancada::Dks(mag82::Dks { teclas: [c, 0, 0, 0], gatilhos: [1, 0, 0, 0], ..Default::default() }),
                    mag82::Avancada::Mt(mag82::Mt { toque: c, segura: c, tempo: 200 }),
                    mag82::Avancada::Tgl(mag82::Tgl { tecla: c, tempo: 200 }),
                    mag82::Avancada::Mpt(mag82::Mpt { teclas: [c, 0, 0], pontos: [500, 1500, 2500] }),
                    mag82::Avancada::End(mag82::End { ao_pressionar: c, ao_soltar: c, atraso: 0 }),
                ]
            };
            let gravar = |t: &mut mag82::Teclado, avancada: &mag82::Avancada| match avancada {
                mag82::Avancada::Dks(dks) => t.definir_dks(INSERT, dks),
                mag82::Avancada::Mt(mt) => t.definir_mt(INSERT, mt),
                mag82::Avancada::Tgl(tgl) => t.definir_tgl(INSERT, tgl),
                mag82::Avancada::Mpt(mpt) => t.definir_mpt(INSERT, mpt),
                mag82::Avancada::End(end) => t.definir_end(INSERT, end),
                _ => Ok(()),
            };
            let mut recusadas: Vec<String> = Vec::new();
            for codigo in &oferecidas {
                for avancada in tipos(*codigo) {
                    if gravar(t, &avancada).is_err() || t.avancada(INSERT)? != avancada {
                        recusadas.push(format!("{codigo:#06x} em {}", crate::avancadas::sigla(&avancada).unwrap_or("?")));
                    }
                }
            }
            let mut especiais_aceitas: Vec<String> = Vec::new();
            for e in mag82::ESPECIAIS.iter().filter(|e| e.codigo != 0 && e.familia != mag82::Familia::Reservada) {
                for avancada in tipos(e.codigo) {
                    if gravar(t, &avancada).is_ok() {
                        especiais_aceitas.push(format!("{} em {}", e.nome, crate::avancadas::sigla(&avancada).unwrap_or("?")));
                    }
                }
            }
            t.remover_avancada(INSERT)?;
            Ok((recusadas, especiais_aceitas))
        },
        move |_, r| match r {
            Ok((recusadas, especiais_aceitas)) => {
                println!("avançadas: {total} funções oferecidas em 5 tipos, recusadas pelo teclado={recusadas:?}");
                println!("avançadas: funções especiais aceitas={especiais_aceitas:?}");
            }
            Err(e) => println!("avançadas: a conferência das funções falhou: {e}"),
        },
    );
    ocioso(ui).await;

    // ----- par com uma tecla que envia função de multimídia: avisa e não grava nada -----
    ui.mudar_modo(Modo::Remapear);
    ui.selecionar(&[A]);
    let volume = t.funcoes.iter().position(|(c, _)| *c == 0x20E9).unwrap();
    t.funcao.set_selected(volume as u32);
    ui.aplicar_funcao(false);
    ocioso(ui).await;
    ui.mudar_modo(Modo::Socd);
    ui.selecionar(&[A, D]);
    for opcao in [3, 4] {
        t.socd_modo.set_selected(opcao);
        ui.aplicar_socd();
        ocioso(ui).await;
    }
    {
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        println!("par com tecla de multimídia: A={:?} D={:?} (A envia {:#06x})", d.avancada[&A], d.avancada[&D], d.atual[&A]);
    }
    ui.mudar_modo(Modo::Remapear);
    ui.selecionar(&[A]);
    ui.aplicar_funcao(true);
    ocioso(ui).await;
    println!("função A restaurada: {}", mag82::nome_tecla(ui.d.borrow().as_ref().unwrap().atual[&A]));
    ui.mudar_modo(Modo::Avancada);
    ui.selecionar(&[INSERT]);

    // ----- macros: monta, grava, liga a uma tecla, confere e desfaz -----
    if ui.d.borrow().as_ref().unwrap().macros.is_some() {
        let antes = ui.d.borrow().as_ref().unwrap().macros.as_ref().unwrap()[0].clone();
        // digitar os passos: Ctrl + C, uma pausa e V; entram na lista sem gravar nada
        ui.pilha.set_visible_child_name("macros");
        let passos0 = ui.macros.quantos_passos();
        let captura = ui.digitar_passos();
        // com MAG82_TESTE_TECLAS, espera alguém (ou o xdotool) digitar no diálogo e mostra o que chegou
        if std::env::var_os("MAG82_TESTE_TECLAS").is_some() {
            pausa(800).await;
            println!("aguardando teclas de verdade");
            pausa(8000).await;
            captura.guardar_pausas(false);
            let texto = mag82::Macro { valida: true, acoes: captura.acoes(), ..Default::default() }.em_texto();
            println!("teclas de verdade: \"{texto}\" diálogo aberto={}", ui.janela.visible_dialog().is_some());
            captura.guardar_pausas(true);
            captura.recomecar();
        }
        for (codigo, pressiona, instante) in
            [(0xE0, true, 0), (0x06, true, 90), (0x06, false, 150), (0xE0, false, 210), (0x19, true, 900), (0x19, false, 960)]
        {
            ui.captura_funcao(&captura, codigo, pressiona, instante);
        }
        pausa(400).await;
        fotografar(ui, prefixo, "macros", "macros-digitar").await;
        let com_pausas = mag82::Macro { valida: true, acoes: captura.acoes(), ..Default::default() }.em_texto();
        captura.guardar_pausas(false);
        let sem_pausas = mag82::Macro { valida: true, acoes: captura.acoes(), ..Default::default() }.em_texto();
        println!("digitar passos: com pausas=\"{com_pausas}\" sem pausas=\"{sem_pausas}\" prévia=\"{}\"", captura.previa());
        captura.usar();
        pausa(400).await;
        println!(
            "digitar passos: entraram na lista={} diálogo fechado={} nada gravado={}",
            ui.macros.quantos_passos() - passos0,
            ui.macros.captura.borrow().is_none(),
            ui.d.borrow().as_ref().unwrap().macros.as_ref().unwrap()[0] == antes
        );
        fotografar(ui, prefixo, "macros", "macros-digitados").await;
        let acoes = mag82::Macro::acoes_de_texto("+lctrl c -lctrl 50ms v").unwrap();
        let nova = mag82::Macro { valida: true, modo: mag82::ModoMacro::TODOS[1], repeticoes: 3, acoes };
        ui.montar_macro(&nova);
        ui.gravar_macro(false);
        ocioso(ui).await;
        let gravada = ui.d.borrow().as_ref().unwrap().macros.as_ref().unwrap()[0].clone();
        println!("macro 1: gravada igual à montada={} ({})", gravada == nova, gravada.em_texto());
        fotografar(ui, prefixo, "macros", "macros").await;
        ui.mudar_modo(Modo::Remapear);
        ui.selecionar(&[W]);
        let macro1 = t.funcoes.iter().position(|(c, _)| *c == mag82::codigo_da_macro(0)).unwrap();
        t.funcao.set_selected(macro1 as u32);
        ui.aplicar_funcao(false);
        ocioso(ui).await;
        println!("W ligada à macro 1: {}", mag82::nome_tecla(ui.d.borrow().as_ref().unwrap().atual[&W]));
        ui.aplicar_funcao(true);
        ocioso(ui).await;
        ui.marcar(false);
        if antes.valida {
            ui.montar_macro(&antes);
            ui.gravar_macro(false);
        } else {
            ui.gravar_macro(true);
        }
        ocioso(ui).await;
        println!("macro 1 de volta ao que era: {}", ui.d.borrow().as_ref().unwrap().macros.as_ref().unwrap()[0] == antes);
    } else {
        println!("este teclado não tem macros");
    }
    ui.mudar_modo(Modo::Atuacao);
    ui.marcar(false);
    ui.mudar_modo(Modo::Atuacao);

    // ----- luz: grava pelo controle e confere lendo do teclado -----
    let brilho0 = ui.luz.teclas.brilho.value();
    ui.luz.teclas.brilho.set_value(77.0);
    pausa(300).await;
    ocioso(ui).await;
    ui.pedir_bruto(false, |t| t.luz(), |_, r| println!("brilho no teclado: {:?}", r.map(|l| l.brilho).ok()));
    ocioso(ui).await;
    ui.luz.teclas.brilho.set_value(brilho0);
    pausa(300).await;
    ocioso(ui).await;

    // ----- luz lateral: mesma coisa, na outra área -----
    if ui.d.borrow().as_ref().is_some_and(|d| d.lateral.is_some()) {
        let lateral0 = ui.luz.lateral.brilho.value();
        ui.luz.lateral.brilho.set_value(66.0);
        pausa(300).await;
        ocioso(ui).await;
        ui.pedir_bruto(
            false,
            |t| Ok((t.luz_de(mag82::AREA_LATERAL)?.brilho, t.luz()?.brilho)),
            |_, r| println!("brilho no teclado (lateral, teclas): {:?}", r.ok()),
        );
        ocioso(ui).await;
        ui.luz.lateral.brilho.set_value(lateral0);
        pausa(300).await;
        ocioso(ui).await;

        // cor fixa em dois LEDs da lateral, conferida lendo do teclado, e de volta ao efeito
        let fixos_no_teclado = |ui: &Rc<Ui>, rotulo: &'static str| {
            let area = ui.d.borrow().as_ref().unwrap().lateral.as_ref().unwrap().area;
            ui.pedir_bruto(
                false,
                move |t| t.grade_de(&area),
                move |_, r| {
                    let fixos: Vec<_> = r
                        .map(|g| (0..g.leds()).filter_map(|i| g.fixa_do_led(i).map(|c| (i + 1, c.hex()))).collect())
                        .unwrap_or_default();
                    println!("{rotulo}: {fixos:?}");
                },
            );
        };
        let ultimo = ui.luz.led_btns.borrow().len() - 1;
        for i in [0, ultimo] {
            ui.luz.led_btns.borrow()[i].set_active(true);
        }
        ui.aplicar_cor_lateral(false);
        ocioso(ui).await;
        fixos_no_teclado(ui, "LEDs fixos da lateral no teclado");
        ocioso(ui).await;
        ui.aplicar_cor_lateral(true);
        ocioso(ui).await;
        fixos_no_teclado(ui, "depois de voltar ao efeito");
        ocioso(ui).await;
        ui.marcar_leds(false);
    } else {
        println!("este teclado não tem luz lateral");
    }

    // ----- perfil pelo seletor, como o usuário faz -----
    let perfil0 = ui.perfil.selected();
    ui.perfil.set_selected(1);
    ocioso(ui).await;
    println!("seletor → perfil ativo: {:?}", ui.d.borrow().as_ref().map(|d| d.perfil_atual));
    ui.perfil.set_selected(perfil0);
    ocioso(ui).await;
    println!("seletor → de volta: {:?}", ui.d.borrow().as_ref().map(|d| d.perfil_atual));

    // ----- perfil trocado por fora (outro programa ou o próprio teclado): a tela acompanha -----
    let por_fora = |indice: u8| {
        std::thread::spawn(move || mag82::Teclado::abrir().and_then(|mut t| t.definir_perfil(indice)).is_ok())
    };
    println!("troca por fora enviada: {:?}", por_fora(2).join().ok());
    pausa(2500).await;
    ocioso(ui).await;
    println!(
        "troca por fora percebida: perfil {:?}, seletor em {}",
        ui.d.borrow().as_ref().map(|d| d.perfil_atual),
        ui.perfil.selected()
    );
    let _ = por_fora(perfil0 as u8).join();
    pausa(2500).await;
    ocioso(ui).await;
    println!("de volta por fora: perfil {:?}", ui.d.borrow().as_ref().map(|d| d.perfil_atual));

    // ----- tecla remapeada por fora (o configurador web, a linha de comando): ao voltar para a
    //       janela, a tela acompanha; sem mudança nenhuma, nada é recarregado -----
    const TECLA_Q: Pos = (2, 1);
    let remapear_por_fora = |codigo: u16| {
        std::thread::spawn(move || mag82::Teclado::abrir().and_then(|mut t| t.definir_funcao(TECLA_Q, codigo)).is_ok())
    };
    let funcao_do_q = ui.d.borrow().as_ref().unwrap().atual[&TECLA_Q];
    println!("remapeamento por fora enviado: {:?}", remapear_por_fora(0x2192).join().ok());
    println!("antes de voltar para a janela, a tela ainda mostra: {:#06x}", ui.d.borrow().as_ref().unwrap().atual[&TECLA_Q]);
    ui.conferir_teclado();
    ocioso(ui).await;
    println!("ao voltar para a janela, a tela mostra: {:#06x}", ui.d.borrow().as_ref().unwrap().atual[&TECLA_Q]);
    let _ = remapear_por_fora(funcao_do_q).join();
    ui.conferir_teclado();
    ocioso(ui).await;
    let retrato_antes = ui.d.borrow().as_ref().unwrap().configuracao();
    ui.conferir_teclado();
    ocioso(ui).await;
    println!(
        "desfeito por fora: {:#06x}; sem mudança, a configuração fica igual={}",
        ui.d.borrow().as_ref().unwrap().atual[&TECLA_Q],
        ui.d.borrow().as_ref().unwrap().configuracao() == retrato_antes
    );

    // ----- falha numa gravação: a tela volta a mostrar o que está no teclado, sem perder edições -----
    ui.selecionar(&[W]);
    t.campo(Campo::Ponto).set_value(1.1);
    ui.silencioso(|| ui.luz.teclas.brilho.set_value(11.0)); // tela diferente do teclado, como após uma gravação que falhou
    ui.pedir(|_| Err::<(), _>(mag82::Erro::SemResposta([0; 4])), |_, ()| println!("ERRO: a falha simulada passou"));
    ocioso(ui).await;
    println!(
        "depois da falha: tela={} brilho voltou={} edição preservada={}",
        ui.tela(),
        ui.luz.teclas.brilho.value() == brilho0,
        t.tocados.borrow().contains(&Campo::Ponto)
    );
    ui.marcar(false);

    // ----- cópia da configuração: exportar, importar e desfazer -----
    let pasta = std::env::temp_dir().join(format!("mag82-teste-copia-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).ok();
    let arquivo = pasta.join("perfil.mag82");
    ui.exportar_para(arquivo.clone());
    ocioso(ui).await;
    let original = std::fs::read_to_string(&arquivo).unwrap_or_default();
    let secoes = ["[atuacao]", "[funcoes]", "[avancadas]", "[macros]", "[luz-teclas]"];
    println!("exportação: arquivo com as seções={}", secoes.iter().all(|s| original.contains(s)));
    ui.importar_de(&arquivo);
    ocioso(ui).await;
    println!("importar o que já está no teclado: sem diálogo={}", ui.disp.dialogo_importar.borrow().is_none());
    // arquivo editado: liga ou desliga o Rapid Trigger do W e muda o brilho das teclas
    let (rt0, brilho_antes) = {
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        (d.atuacao[&W].rapid_trigger(), d.luz.brilho)
    };
    let brilho_novo = if brilho_antes == 40 { 60 } else { 40 };
    let do_w = format!("{},{} ", W.0, W.1);
    let (mut trocou_w, mut trocou_brilho) = (false, false);
    let editado: Vec<String> = original
        .lines()
        .map(|linha| {
            if !trocou_w && linha.starts_with(&do_w) {
                trocou_w = true;
                return if rt0 { linha.replacen(" sim ", " nao ", 1) } else { linha.replacen(" nao ", " sim ", 1) };
            }
            if !trocou_brilho && linha.starts_with("brilho ") {
                trocou_brilho = true;
                return format!("brilho {brilho_novo}");
            }
            linha.to_string()
        })
        .collect();
    let outro = pasta.join("editado.mag82");
    std::fs::write(&outro, editado.join("\n")).ok();
    let responder = |resposta: &str| {
        let dialogo = ui.disp.dialogo_importar.borrow_mut().take();
        if let Some(dialogo) = &dialogo {
            dialogo.emit_by_name_with_details::<()>("response", glib::Quark::from_str(resposta), &[&resposta]);
            dialogo.force_close();
        }
        dialogo
    };
    ui.importar_de(&outro);
    ocioso(ui).await;
    fotografar(ui, prefixo, "disp", "importar-confirmacao").await;
    let corpo = responder("importar").map(|d| d.body().to_string()).unwrap_or_default();
    ocioso(ui).await;
    pausa(300).await;
    ocioso(ui).await;
    {
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        println!(
            "importação: diálogo lista o que muda={} Rapid Trigger do W trocou={} brilho novo={}",
            corpo.contains("atuação de 1 tecla") && corpo.contains("luz das teclas"),
            d.atuacao[&W].rapid_trigger() != rt0,
            d.luz.brilho == brilho_novo
        );
    }
    // desfazer é importar a configuração que foi guardada antes
    let guardada = mag82::registro::Registro::caminho_padrao("antes-da-ultima-importacao.mag82");
    ui.importar_de(&guardada);
    ocioso(ui).await;
    pausa(300).await;
    responder("importar");
    ocioso(ui).await;
    pausa(300).await;
    ocioso(ui).await;
    println!("importação desfeita: {}", antes == retrato(ui));
    // copiar para outro perfil: troca de perfil, importa o arquivo editado, confere, desfaz e volta
    let editado_de_novo = pasta.join("para-o-outro.mag82");
    std::fs::write(&editado_de_novo, editado.join("\n")).ok();
    let perfil0 = ui.d.borrow().as_ref().unwrap().perfil_atual;
    let outro_perfil = if perfil0 == 1 { 0 } else { 1 };
    ui.trocar_perfil(outro_perfil);
    ocioso(ui).await;
    let antes_no_outro = retrato(ui);
    ui.importar_de(&editado_de_novo);
    ocioso(ui).await;
    pausa(300).await;
    let perguntou = responder("importar").is_some();
    ocioso(ui).await;
    pausa(300).await;
    ocioso(ui).await;
    let chegou = {
        let dados = ui.d.borrow();
        let d = dados.as_ref().unwrap();
        d.perfil_atual == outro_perfil && d.atuacao[&W].rapid_trigger() != rt0 && d.luz.brilho == brilho_novo
    };
    if perguntou {
        ui.importar_de(&guardada);
        ocioso(ui).await;
        pausa(300).await;
        responder("importar");
        ocioso(ui).await;
        pausa(300).await;
        ocioso(ui).await;
    }
    let outro_restaurado = antes_no_outro == retrato(ui);
    ui.trocar_perfil(perfil0);
    ocioso(ui).await;
    println!(
        "cópia para outro perfil: chegou={chegou} o outro perfil voltou ao que era={outro_restaurado} este ficou como estava={}",
        antes == retrato(ui)
    );
    // o que o programa não conhece não é gravado: o arquivo é recusado antes de qualquer gravação
    std::fs::write(&outro, "mag82-configuracao 1\n[funcoes]\n0 1,14 0xf203\n").ok();
    ui.importar_de(&outro);
    ocioso(ui).await;
    fotografar(ui, prefixo, "disp", "importar-recusado").await;
    let recusa = responder("fechar").and_then(|d| d.heading()).map(|t| t.to_string()).unwrap_or_default();
    println!("arquivo com função desconhecida: recusado={} nada mudou={}", recusa.contains("não pode ser importado"), antes == retrato(ui));
    std::fs::remove_dir_all(&pasta).ok();
    pausa(400).await;

    // ----- troca automática de perfil: liga, cria uma regra, desliga -----
    // só com o teclado simulado, que roda com uma pasta de ajustes própria: no teclado de verdade
    // o teste mexeria nos ajustes de quem o roda
    if mag82::simulado::ligado() {
        use mag82::automatico::{caminho_do_inicio, Ajustes};
        let a = &ui.disp.auto;
        ui.pilha.set_visible_child_name("disp");
        a.linha.set_enable_expansion(true);
        a.linha.set_expanded(true);
        pausa(300).await;
        a.programa.set_selected(0);
        a.perfil.set_selected(1);
        ui.adicionar_regra();
        pausa(300).await;
        fotografar(ui, prefixo, "disp", "disp-automatico").await;
        let ajustes = Ajustes::ler();
        println!(
            "troca automática ligada: ajuste={} regras={} na tela={} perfil da regra={:?} inicia com a sessão={}",
            ajustes.ligado,
            ajustes.regras.len(),
            a.quantas_regras(),
            ajustes.regras.first().map(|r| r.perfil(ajustes.perfil_dos_arquivos)),
            caminho_do_inicio().exists()
        );
        // regra com arquivo: usa o perfil reservado, que aparece para escolher
        let arquivo_da_regra = std::env::temp_dir().join(format!("mag82-teste-regra-{}.mag82", std::process::id()));
        std::fs::write(&arquivo_da_regra, "mag82-configuracao 1\n[funcoes]\n0 1,14 abrir-a-calculadora\n").ok();
        ui.adicionar_regra_com_arquivo("um-jogo", &arquivo_da_regra);
        ui.adicionar_regra_com_arquivo("outro-jogo", std::path::Path::new("/nao/existe.mag82"));
        pausa(300).await;
        fotografar(ui, prefixo, "disp", "disp-automatico-arquivo").await;
        let ajustes = Ajustes::ler();
        println!(
            "regra com arquivo: regras={} na tela={} usa o perfil reservado={:?} arquivo ruim recusado={}",
            ajustes.regras.len(),
            a.quantas_regras(),
            ajustes.regras.last().map(|r| r.perfil(ajustes.perfil_dos_arquivos)),
            !ajustes.regras.iter().any(|r| r.programa == "outro-jogo")
        );
        std::fs::remove_file(&arquivo_da_regra).ok();
        // "só com a janela em foco": a chave só fica disponível onde dá para saber o foco
        let da_para_saber = mag82::automatico::foco_disponivel();
        if da_para_saber {
            a.so_em_foco.set_active(true);
            pausa(200).await;
        }
        println!(
            "janela em foco: chave disponível como deve={} ajuste acompanha a chave={}",
            a.so_em_foco.is_sensitive() == da_para_saber,
            Ajustes::ler().so_em_foco == da_para_saber
        );
        a.linha.set_enable_expansion(false);
        pausa(300).await;
        println!("troca automática desligada: ajuste={} inicia com a sessão={}", Ajustes::ler().ligado, caminho_do_inicio().exists());
        Ajustes::default().salvar().ok();
        ui.limpar_aviso();
    }

    // ----- teclado some e volta: reconecta sozinho -----
    ui.sem_teclado("desconexão simulada");
    println!("sem teclado: tela={}", ui.tela());
    pausa(2500).await;
    ocioso(ui).await;
    println!("reconectou sozinho: tela={} dados={}", ui.tela(), ui.d.borrow().is_some());

    println!("restaurado: {}", antes == retrato(ui));
}
