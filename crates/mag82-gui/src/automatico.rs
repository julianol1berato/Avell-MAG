//! Troca automática de perfil conforme o programa aberto: a linha que se abre no grupo Perfil da
//! página Dispositivo. Aqui só se editam os ajustes; quem troca o perfil é o vigia
//! (`mag82 vigiar`), que roda em segundo plano enquanto o recurso está ligado.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;
use mag82::automatico::{self, Ajustes, Alvo};

use crate::ui::Ui;

/// Última opção da lista de perfis de uma regra nova: em vez de um perfil, um arquivo.
const OPCAO_ARQUIVO: &str = "Um arquivo de configuração…";
const DESLIGADO: &str = "Desligado: nada do programa roda em segundo plano";
const LIGADO: &str = "Ligado: um vigia confere os programas abertos a cada dois segundos, mesmo com esta janela fechada";

pub struct PainelAuto {
    pub linha: adw::ExpanderRow,
    regras: RefCell<Vec<adw::ActionRow>>,
    /// Programas abertos, na ordem da lista de escolha.
    nomes: RefCell<Vec<String>>,
    pub programa: gtk::DropDown,
    pub perfil: gtk::DropDown,
    nova: adw::ActionRow,
    pub so_em_foco: adw::SwitchRow,
    /// O perfil em que as regras com arquivo gravam; só aparece quando há alguma.
    reservado: adw::ActionRow,
    pub dos_arquivos: gtk::DropDown,
    atualizar: gtk::Button,
    adicionar: gtk::Button,
}

impl PainelAuto {
    pub fn construir() -> Self {
        let linha = adw::ExpanderRow::builder()
            .title("Trocar de perfil conforme o programa aberto")
            .subtitle(DESLIGADO)
            .show_enable_switch(true)
            .enable_expansion(false)
            .build();
        let programa = gtk::DropDown::builder()
            .enable_search(true)
            .expression(gtk::PropertyExpression::new(gtk::StringObject::static_type(), gtk::Expression::NONE, "string"))
            .valign(gtk::Align::Center)
            .tooltip_text("Programas abertos agora. Abra o programa ou o jogo para ele aparecer aqui")
            .build();
        programa.set_size_request(200, -1);
        let atualizar = gtk::Button::builder()
            .icon_name("view-refresh-symbolic")
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .tooltip_text("Ler de novo os programas abertos")
            .build();
        let perfil = gtk::DropDown::builder().valign(gtk::Align::Center).build();
        let adicionar = gtk::Button::builder().label("Adicionar").valign(gtk::Align::Center).build();
        let caixa = gtk::Box::builder().spacing(8).valign(gtk::Align::Center).build();
        caixa.append(&programa);
        caixa.append(&atualizar);
        caixa.append(&gtk::Label::builder().label("usa o").css_classes(["dim-label"]).build());
        caixa.append(&perfil);
        caixa.append(&adicionar);
        let nova = adw::ActionRow::builder().title("Nova regra").build();
        nova.add_suffix(&caixa);
        linha.add_row(&nova);
        let so_em_foco = adw::SwitchRow::builder().title("Só com a janela do programa em foco").build();
        linha.add_row(&so_em_foco);
        let dos_arquivos = gtk::DropDown::builder().valign(gtk::Align::Center).build();
        let reservado = adw::ActionRow::builder()
            .title("Perfil das regras com arquivo")
            .subtitle("A configuração do arquivo é gravada neste perfil quando o programa abre: o que houver nele é substituído")
            .build();
        reservado.add_suffix(&dos_arquivos);
        Self {
            linha,
            regras: RefCell::new(Vec::new()),
            nomes: RefCell::new(Vec::new()),
            programa,
            perfil,
            nova,
            so_em_foco,
            reservado,
            dos_arquivos,
            atualizar,
            adicionar,
        }
    }

    pub fn ler_programas(&self) {
        let nomes: Vec<String> = automatico::programas_para_escolher().into_iter().filter(|n| !n.starts_with("mag82")).collect();
        let nomes_ref: Vec<&str> = nomes.iter().map(String::as_str).collect();
        self.programa.set_model(Some(&gtk::StringList::new(&nomes_ref)));
        *self.nomes.borrow_mut() = nomes;
    }

    #[cfg_attr(not(feature = "autoteste"), allow(dead_code))]
    pub fn quantas_regras(&self) -> usize {
        self.regras.borrow().len()
    }
}

pub fn ligar(ui: &Rc<Ui>) {
    let p = &ui.disp.auto;
    let ui2 = ui.clone();
    p.linha.connect_enable_expansion_notify(move |linha| {
        if !ui2.carregando.get() {
            ui2.ligar_automatico(linha.enables_expansion());
        }
    });
    let ui2 = ui.clone();
    p.atualizar.connect_clicked(move |_| ui2.disp.auto.ler_programas());
    let ui2 = ui.clone();
    p.linha.connect_expanded_notify(move |linha| {
        if linha.is_expanded() {
            ui2.disp.auto.ler_programas();
        }
    });
    let ui2 = ui.clone();
    p.adicionar.connect_clicked(move |_| ui2.adicionar_regra());
    let ui2 = ui.clone();
    p.so_em_foco.connect_active_notify(move |chave| {
        if ui2.carregando.get() {
            return;
        }
        let mut ajustes = Ajustes::ler();
        ajustes.so_em_foco = chave.is_active();
        ui2.guardar_regras(&ajustes, if chave.is_active() { "As regras valem só com a janela em foco" } else { "As regras valem enquanto o programa está aberto" });
    });
    let ui2 = ui.clone();
    p.dos_arquivos.connect_selected_notify(move |lista| {
        if ui2.carregando.get() {
            return;
        }
        let mut ajustes = Ajustes::ler();
        ajustes.perfil_dos_arquivos = lista.selected() as u8;
        ui2.guardar_regras(&ajustes, "Perfil das regras com arquivo alterado");
    });
}

impl Ui {
    pub fn preencher_automatico(self: &Rc<Self>, perfis: &[String]) {
        let p = &self.disp.auto;
        let ajustes = Ajustes::ler();
        let nomes_ref: Vec<&str> = perfis.iter().map(String::as_str).collect();
        let escolhido = p.perfil.selected();
        let com_arquivo: Vec<&str> = nomes_ref.iter().copied().chain([OPCAO_ARQUIVO]).collect();
        p.perfil.set_model(Some(&gtk::StringList::new(&com_arquivo)));
        p.perfil.set_selected(if (escolhido as usize) <= perfis.len() { escolhido } else { 0 });
        // no Wayland não há como saber a janela em foco: a chave fica apagada e diz por quê
        let da_para_saber = automatico::foco_disponivel();
        p.so_em_foco.set_sensitive(da_para_saber);
        p.so_em_foco.set_subtitle(if da_para_saber {
            "Ao passar para outra janela, o teclado volta ao perfil de antes"
        } else {
            "Nesta sessão não dá para saber qual janela está em foco: as regras valem enquanto o programa está aberto"
        });
        self.silencioso(|| {
            p.so_em_foco.set_active(ajustes.so_em_foco && da_para_saber);
            p.linha.set_enable_expansion(ajustes.ligado);
            p.dos_arquivos.set_model(Some(&gtk::StringList::new(&nomes_ref)));
            p.dos_arquivos.set_selected(u32::from(ajustes.perfil_dos_arquivos).min(perfis.len().saturating_sub(1) as u32));
        });
        p.linha.set_subtitle(if ajustes.ligado { LIGADO } else { DESLIGADO });
        if p.nomes.borrow().is_empty() {
            p.ler_programas();
        }
        for antiga in p.regras.borrow_mut().drain(..) {
            p.linha.remove(&antiga);
        }
        // as regras ficam acima das linhas de ajuste: elas saem e voltam para o fim
        if p.reservado.parent().is_some() {
            p.linha.remove(&p.reservado);
        }
        p.linha.remove(&p.so_em_foco);
        p.linha.remove(&p.nova);
        let nome_do_perfil = |indice: u8| {
            perfis.get(indice as usize).cloned().unwrap_or_else(|| format!("Perfil {} (o teclado não tem)", indice + 1))
        };
        for regra in &ajustes.regras {
            let usa = match &regra.alvo {
                Alvo::Perfil(perfil) => nome_do_perfil(*perfil),
                Alvo::Arquivo(caminho) => format!(
                    "a configuração de {}, gravada em {}",
                    caminho.file_name().map_or_else(|| caminho.display().to_string(), |n| n.to_string_lossy().into_owned()),
                    nome_do_perfil(ajustes.perfil_dos_arquivos)
                ),
            };
            let linha = adw::ActionRow::builder().title(&regra.programa).subtitle(format!("Enquanto estiver aberto, o teclado usa: {usa}")).build();
            let tirar = gtk::Button::builder()
                .icon_name("window-close-symbolic")
                .css_classes(["flat"])
                .valign(gtk::Align::Center)
                .tooltip_text("Tirar esta regra")
                .build();
            let (ui, programa) = (self.clone(), regra.programa.clone());
            tirar.connect_clicked(move |_| ui.remover_regra(&programa));
            linha.add_suffix(&tirar);
            p.linha.add_row(&linha);
            p.regras.borrow_mut().push(linha);
        }
        if ajustes.usa_arquivos() {
            p.linha.add_row(&p.reservado);
        }
        p.linha.add_row(&p.so_em_foco);
        p.linha.add_row(&p.nova);
    }

    fn perfis_conhecidos(&self) -> Vec<String> {
        self.d.borrow().as_ref().map(|d| d.perfis.clone()).unwrap_or_default()
    }

    pub fn ligar_automatico(self: &Rc<Self>, ligado: bool) {
        let mag82 = automatico::linha_de_comando();
        let mut feito = automatico::ligar(ligado, &mag82);
        // o autoteste confere os ajustes, mas não deixa um vigia rodando na máquina de quem testa
        if ligado && feito.is_ok() && !cfg!(feature = "autoteste") {
            feito = automatico::iniciar_vigia(&mag82);
        }
        match feito {
            Ok(()) if ligado => self.avisar("Troca automática de perfil ligada"),
            Ok(()) => self.avisar("Troca automática de perfil desligada"),
            Err(erro) => self.avisar_erro(&erro.to_string()),
        }
        self.preencher_automatico(&self.perfis_conhecidos());
    }

    pub fn adicionar_regra(self: &Rc<Self>) {
        let p = &self.disp.auto;
        let Some(programa) = p.nomes.borrow().get(p.programa.selected() as usize).cloned() else {
            self.avisar_erro("Abra o programa ou o jogo e clique em atualizar para ele aparecer na lista");
            return;
        };
        let escolhido = p.perfil.selected() as usize;
        if escolhido >= self.perfis_conhecidos().len() {
            return self.escolher_arquivo_da_regra(programa);
        }
        let mut ajustes = Ajustes::ler();
        ajustes.definir_regra(&programa, Alvo::Perfil(escolhido as u8));
        self.guardar_regras(&ajustes, &format!("Regra guardada para {programa}"));
    }

    fn escolher_arquivo_da_regra(self: &Rc<Self>, programa: String) {
        let filtro = gtk::FileFilter::new();
        filtro.set_name(Some("Configuração do MAG82"));
        filtro.add_pattern("*.mag82");
        let filtros = gio::ListStore::new::<gtk::FileFilter>();
        filtros.append(&filtro);
        let dialogo = gtk::FileDialog::builder().title("Configuração para este programa").filters(&filtros).modal(true).build();
        let ui = self.clone();
        dialogo.open(Some(&self.janela), gio::Cancellable::NONE, move |escolha| {
            if let Some(caminho) = escolha.ok().and_then(|arquivo| arquivo.path()) {
                ui.adicionar_regra_com_arquivo(&programa, &caminho);
            }
        });
    }

    /// Cria a regra que usa um arquivo de configuração; o arquivo é lido antes, para um engano
    /// aparecer agora e não quando o programa abrir.
    pub fn adicionar_regra_com_arquivo(self: &Rc<Self>, programa: &str, caminho: &std::path::Path) {
        if let Err(erro) = automatico::ler_arquivo(caminho) {
            return self.avisar_erro(&format!("Esse arquivo não serve para uma regra: {erro}"));
        }
        let mut ajustes = Ajustes::ler();
        ajustes.definir_regra(programa, Alvo::Arquivo(caminho.to_path_buf()));
        self.guardar_regras(&ajustes, &format!("Regra guardada para {programa}, com a configuração do arquivo"));
    }

    fn remover_regra(self: &Rc<Self>, programa: &str) {
        let mut ajustes = Ajustes::ler();
        ajustes.remover_regra(programa);
        self.guardar_regras(&ajustes, &format!("Regra de {programa} removida"));
    }

    pub(crate) fn guardar_regras(self: &Rc<Self>, ajustes: &Ajustes, aviso: &str) {
        match ajustes.salvar() {
            Ok(()) => self.avisar(aviso),
            Err(erro) => self.avisar_erro(&erro.to_string()),
        }
        self.preencher_automatico(&self.perfis_conhecidos());
    }
}
