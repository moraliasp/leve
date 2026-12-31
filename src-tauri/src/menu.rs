//! Menu nativo: todo atalho vive aqui (`build_menu`) e dispara o evento `menu`; o frontend mapeia em
//! `actions`. As marcas e o Salvar são espelho do frontend (`sync_menu`).

use serde::Deserialize;
use tauri::{
    AppHandle, Emitter, Manager, State, Wry,
    menu::{CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
};

use crate::{AppState, i18n};

/// O que o menu mostra, inteiro a cada chamada: quem guarda é o frontend, o Rust só espelha.
#[derive(Deserialize)]
pub struct MenuState {
    style: String,
    width: String,
    font: String,
    /// Exibir › Carregar imagens remotas.
    remote: bool,
    /// Exibir › Mostrar conteúdo oculto.
    hidden: bool,
    /// Arquivo › Salvar…: só o documento colado tem o que salvar.
    save: bool,
}

/// Se o item de marcar com esse id fica marcado.
fn is_checked(id: &str, menu: &MenuState) -> bool {
    match id {
        "remote-auto" => menu.remote,
        "show-hidden" => menu.hidden,
        _ => match id.split_once('-') {
            Some(("style", v)) => v == menu.style,
            Some(("width", v)) => v == menu.width,
            Some(("font", v)) => v == menu.font,
            _ => false,
        },
    }
}

/// Marca, no grupo do item (`style-*`, `width-*` ou `font-*`), só o item com esse id.
fn check_view_item(state: &AppState, id: &str) {
    let Some(prefix) = id.split('-').next() else {
        return;
    };
    for item in state.menu_checks.lock().unwrap().iter() {
        let item_id = &item.id().0;
        if item_id.starts_with(prefix) {
            let _ = item.set_checked(item_id == id);
        }
    }
}

/// Frontend informa o estado do menu no início e a cada troca.
#[tauri::command]
pub fn sync_menu(state: State<AppState>, menu: MenuState) {
    for item in state.menu_checks.lock().unwrap().iter() {
        let _ = item.set_checked(is_checked(&item.id().0, &menu));
    }
    if let Some(item) = state.save_item.lock().unwrap().as_ref() {
        let _ = item.set_enabled(menu.save);
    }
}

/// Atalho de cada item do menu: a lista que `build_menu` registra e que o Windows consulta quando
/// o foco está no WebView (`accel.rs`). A tela Atalhos espelha esta lista (`src/shortcuts.ts`).
const ACCELERATORS: &[(&str, &str)] = &[
    ("open", "CmdOrCtrl+O"),
    ("open-folder", "CmdOrCtrl+Shift+O"),
    ("quick-open", "CmdOrCtrl+P"),
    ("open-clipboard", "CmdOrCtrl+Shift+V"),
    ("save", "CmdOrCtrl+S"),
    ("reload", "CmdOrCtrl+R"),
    ("reveal", "CmdOrCtrl+Shift+R"),
    ("open-in-editor", "CmdOrCtrl+E"),
    ("print", "CmdOrCtrl+Shift+P"),
    ("copy-rich", "CmdOrCtrl+Shift+C"),
    ("annotate", "CmdOrCtrl+Shift+A"),
    ("copy-review", "CmdOrCtrl+Shift+N"),
    ("find", "CmdOrCtrl+F"),
    ("toggle-toc", "CmdOrCtrl+B"),
    ("toggle-tree", "CmdOrCtrl+Shift+E"),
    ("next-change", "CmdOrCtrl+Shift+Down"),
    ("prev-change", "CmdOrCtrl+Shift+Up"),
    ("cycle-theme", "CmdOrCtrl+Shift+L"),
    ("zoom-in", "CmdOrCtrl+="),
    ("zoom-out", "CmdOrCtrl+-"),
    ("zoom-reset", "CmdOrCtrl+0"),
    ("back", "CmdOrCtrl+["),
    ("forward", "CmdOrCtrl+]"),
    ("close-tab", "CmdOrCtrl+W"),
    ("close-window", "CmdOrCtrl+Shift+W"),
    ("next-tab", "CmdOrCtrl+Shift+]"),
    ("prev-tab", "CmdOrCtrl+Shift+["),
    ("shortcuts", "CmdOrCtrl+/"),
    ("preferences", "CmdOrCtrl+,"),
];

fn accelerator(id: &str) -> Option<&'static str> {
    ACCELERATORS.iter().find(|(i, _)| *i == id).map(|(_, a)| *a)
}

/// (tecla virtual do Windows, Ctrl, Shift, Alt) de um atalho de `ACCELERATORS`.
#[cfg(any(windows, test))]
fn parse_accelerator(accel: &str) -> Option<(u32, bool, bool, bool)> {
    let (mut ctrl, mut shift, mut alt, mut key) = (false, false, false, None);
    for part in accel.split('+') {
        match part {
            "CmdOrCtrl" => ctrl = true,
            "Shift" => shift = true,
            "Alt" => alt = true,
            "=" => key = Some(0xBB), // VK_OEM_PLUS
            "-" => key = Some(0xBD), // VK_OEM_MINUS
            "," => key = Some(0xBC), // VK_OEM_COMMA
            "/" => key = Some(0xBF), // VK_OEM_2
            "[" => key = Some(0xDB), // VK_OEM_4
            "]" => key = Some(0xDD), // VK_OEM_6
            "Up" => key = Some(0x26),
            "Down" => key = Some(0x28),
            k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => {
                key = Some(u32::from(k.as_bytes()[0].to_ascii_uppercase()));
            }
            _ => return None,
        }
    }
    key.map(|k| (k, ctrl, shift, alt))
}

/// Nome GDK da tecla que o Shift produz no nível 1 do layout, para atalho com Shift sobre pontuação
/// (`accel_gtk.rs`). O GTK compara o keyval já traduzido (Shift+] chega como `braceright`), e o `muda`
/// registra o do nível 0 (`bracketright`), que nunca casa. Pontuação com Shift em `ACCELERATORS` sem
/// entrada aqui falha em `todo_atalho_com_shift_sobre_pontuacao_tem_keyval_do_gtk`.
#[cfg(any(target_os = "linux", test))]
fn shifted_keyval(accel: &str) -> Option<&'static str> {
    // Só Ctrl+Shift+tecla, os modificadores que `accel_gtk.rs` liga.
    match accel.split('+').collect::<Vec<_>>()[..] {
        ["CmdOrCtrl", "Shift", "["] => Some("braceleft"),
        ["CmdOrCtrl", "Shift", "]"] => Some("braceright"),
        _ => None,
    }
}

/// (id, nome GDK da tecla) dos atalhos de `ACCELERATORS` que o GTK só casa pelo keyval do Shift.
#[cfg(any(target_os = "linux", test))]
pub fn gtk_shifted() -> Vec<(&'static str, &'static str)> {
    ACCELERATORS
        .iter()
        .filter_map(|(id, a)| shifted_keyval(a).map(|k| (*id, k)))
        .collect()
}

/// Id do item de menu dessa combinação de teclas pelo VK do layout US, se houver.
#[cfg(any(windows, test))]
fn shortcut_for(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<&'static str> {
    ACCELERATORS
        .iter()
        .find(|(_, a)| parse_accelerator(a) == Some((vk, ctrl, shift, alt)))
        .map(|(id, _)| *id)
}

/// Pontuação de um atalho de `ACCELERATORS` (`[` em `CmdOrCtrl+Shift+[`); letra, dígito e seta não.
#[cfg(any(windows, test))]
fn punctuation(accel: &str) -> Option<char> {
    let key = accel.rsplit('+').next()?;
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_punctuation() => Some(c),
        _ => None,
    }
}

/// Tecla OEM de pontuação, a que muda de caractere com o layout: `VK_OEM_1` a `VK_OEM_3`
/// (`0xBA..=0xC0`, com `VK_OEM_PLUS`, `_COMMA`, `_MINUS` e `_PERIOD`), `VK_ABNT_C1` (`0xC1`, a barra
/// extra do ABNT2), `VK_OEM_4` a `VK_OEM_8` (`0xDB..=0xDF`) e `VK_OEM_102` (`0xE2`). Fora: letra,
/// dígito (no AZERTY o 6 imprime `-`), seta e o teclado numérico, inclusive o `VK_ABNT_C2` (`0xC2`),
/// que é o separador do numérico do ABNT2.
#[cfg(any(windows, test))]
fn is_oem_punctuation(vk: u32) -> bool {
    matches!(vk, 0xBA..=0xC1 | 0xDB..=0xDF | 0xE2)
}

/// Id do item de menu da tecla que o Windows entregou (`accel.rs`): `vk` é a tecla virtual, `ch` o
/// caractere sem Shift que o layout ativo dá a ela (`None` se o Windows não disse). Pontuação muda de
/// tecla e de VK entre layouts (no ABNT2 o `[` tem o VK do `]` do US, #111), então a tecla OEM de
/// pontuação (`is_oem_punctuation`) cujo caractere é de um atalho casa pelo caractere, e só por ele.
/// As outras seguem o VK do US, como o acelerador nativo: letra, dígito, seta e teclado numérico, e
/// tecla OEM cujo caractere não é de atalho (no alemão a tecla `+` continua Ctrl+=). Alt nunca casa:
/// Ctrl+Alt é o AltGr.
#[cfg(any(windows, test))]
pub fn shortcut_for_key(
    vk: u32,
    ch: Option<char>,
    ctrl: bool,
    shift: bool,
    alt: bool,
) -> Option<&'static str> {
    if let Some(c) = ch.filter(|_| is_oem_punctuation(vk))
        && ACCELERATORS.iter().any(|(_, a)| punctuation(a) == Some(c))
    {
        return ACCELERATORS
            .iter()
            .find(|(_, a)| {
                punctuation(a) == Some(c)
                    && parse_accelerator(a).map(|(_, ct, sh, al)| (ct, sh, al))
                        == Some((ctrl, shift, alt))
            })
            .map(|(id, _)| *id);
    }
    shortcut_for(vk, ctrl, shift, alt)
}

/// Menu nativo no idioma atual (`i18n`). Chamado no `setup` e de novo por `set_locale`; o
/// tratamento dos cliques (`on_menu_event`) é registrado uma vez só, no `setup`.
pub fn build_menu(app: &AppHandle) -> tauri::Result<()> {
    let s = i18n::s();
    let item = |id: &str, label: &str| {
        let b = MenuItemBuilder::with_id(id, label);
        match accelerator(id) {
            Some(a) => b.accelerator(a),
            None => b,
        }
        .build(app)
    };
    let open = item("open", s.open)?;
    let open_folder = item("open-folder", s.open_folder)?;
    let close_folder = item("close-folder", s.close_folder)?;
    // Mod+P é o abrir rápido, como nos editores; Imprimir foi para Mod+Shift+P (docs/decisoes.md).
    let quick_open = item("quick-open", s.quick_open)?;
    let open_clipboard = item("open-clipboard", s.open_clipboard)?;
    // Desligado até o frontend dizer que o ativo é o documento colado (`sync_menu`).
    let save = item("save", s.save)?;
    save.set_enabled(false)?;
    *app.state::<AppState>().save_item.lock().unwrap() = Some(save.clone());
    let reload = item("reload", s.reload)?;
    let reveal = item("reveal", s.reveal)?;
    let open_in_editor = item("open-in-editor", s.open_in_editor)?;
    let clear_recent = item("clear-recent", s.clear_recent)?;
    let print = item("print", s.print)?;
    let export_html = item("export-html", s.export_html)?;
    let copy_html = item("copy-html", s.copy_html)?;
    let copy_rich = item("copy-rich", s.copy_rich)?;
    let annotate = item("annotate", s.annotate)?;
    let copy_review = item("copy-review", s.copy_review)?;
    let find = item("find", s.find)?;
    let toc = item("toggle-toc", s.toc)?;
    let tree = item("toggle-tree", s.tree)?;
    let next_change = item("next-change", s.next_change)?;
    let prev_change = item("prev-change", s.prev_change)?;
    let clear_changes = item("clear-changes", s.clear_changes)?;
    let theme = item("cycle-theme", s.theme)?;
    let zoom_in = item("zoom-in", s.zoom_in)?;
    let zoom_out = item("zoom-out", s.zoom_out)?;
    let zoom_reset = item("zoom-reset", s.zoom_reset)?;
    let back = item("back", s.back)?;
    let forward = item("forward", s.forward)?;
    let close_tab = item("close-tab", s.close_tab)?;
    let close_window = item("close-window", s.close_window)?;
    let next_tab = item("next-tab", s.next_tab)?;
    let prev_tab = item("prev-tab", s.prev_tab)?;
    let shortcuts = item("shortcuts", s.shortcuts)?;
    let sample = item("sample", s.sample)?;
    // Sobre e Verificar atualizações são telas do app, iguais nos dois sistemas: no macOS ficam no
    // menu do app, como manda a convenção; nos outros, em Ajuda.
    let about = item("about", s.about)?;
    #[cfg(not(feature = "mas"))]
    let check_updates = item("check-updates", s.check_updates)?;
    // Preferências é tela do app (`#prefs` em index.html): no macOS fica no menu do app, acima
    // de Serviços, como manda a convenção; no Windows e no Linux, em Editar.
    let preferences = item("preferences", s.preferences)?;

    let file = SubmenuBuilder::new(app, s.file)
        .item(&open)
        .item(&open_folder)
        .item(&quick_open)
        .item(&close_folder)
        .item(&open_clipboard)
        .item(&save)
        .separator()
        .item(&reload)
        .item(&reveal)
        .item(&open_in_editor)
        .separator()
        .item(&clear_recent)
        .separator()
        .item(&print)
        .item(&export_html)
        .item(&copy_html)
        .separator()
        .item(&close_tab)
        .item(&close_window)
        .build()?;
    let edit = SubmenuBuilder::new(app, s.edit)
        .copy_with_text(s.copy)
        .item(&copy_rich)
        .select_all_with_text(s.select_all)
        .separator()
        .item(&annotate)
        .item(&copy_review)
        .separator()
        .item(&find);
    #[cfg(not(target_os = "macos"))]
    let edit = edit.separator().item(&preferences);
    let edit = edit.build()?;
    // Marcação vem do frontend (`sync_menu`) logo depois de montar.
    let mut checks = Vec::new();
    let mut check = |id: &str, label: &str, on: bool| -> tauri::Result<CheckMenuItem<Wry>> {
        let item = CheckMenuItemBuilder::with_id(id, label)
            .checked(on)
            .build(app)?;
        checks.push(item.clone());
        Ok(item)
    };
    // GitHub é nome próprio do visual (e da base, src/markdown.css): o mesmo nos dois idiomas.
    let st_github = check("style-github", "GitHub", true)?;
    let st_editor = check("style-editor", s.style_editor, false)?;
    let st_terminal = check("style-terminal", s.style_terminal, false)?;
    let st_livro = check("style-livro", s.style_livro, false)?;
    let w_narrow = check("width-narrow", s.width_narrow, false)?;
    let w_normal = check("width-normal", s.width_normal, true)?;
    let w_wide = check("width-wide", s.width_wide, false)?;
    let f_auto = check("font-auto", s.font_auto, true)?;
    let f_sans = check("font-sans", "Sans", false)?;
    let f_serif = check("font-serif", "Serif", false)?;
    let f_mono = check("font-mono", "Mono", false)?;
    // Desligado por padrão (privacidade); o frontend liga se a preferência salva mandar.
    let remote_auto = check("remote-auto", s.remote, false)?;
    // Desligado por padrão: o documento só avisa; o frontend liga se a preferência mandar.
    let show_hidden = check("show-hidden", s.show_hidden, false)?;
    *app.state::<AppState>().menu_checks.lock().unwrap() = checks;
    let style = SubmenuBuilder::new(app, s.style)
        .items(&[&st_github, &st_editor, &st_terminal, &st_livro])
        .build()?;
    let width = SubmenuBuilder::new(app, s.width)
        .items(&[&w_narrow, &w_normal, &w_wide])
        .build()?;
    let font = SubmenuBuilder::new(app, s.font)
        .item(&f_auto)
        .separator()
        .items(&[&f_sans, &f_serif, &f_mono])
        .build()?;

    let view = SubmenuBuilder::new(app, s.view)
        .item(&tree)
        .item(&toc)
        .item(&theme)
        .separator()
        .item(&style)
        .item(&width)
        .item(&font)
        .separator()
        .item(&remote_auto)
        .item(&show_hidden)
        .separator()
        .item(&next_change)
        .item(&prev_change)
        .item(&clear_changes)
        .separator()
        .item(&zoom_in)
        .item(&zoom_out)
        .item(&zoom_reset)
        .build()?;
    let go = SubmenuBuilder::new(app, s.go)
        .item(&back)
        .item(&forward)
        .separator()
        .item(&next_tab)
        .item(&prev_tab)
        .build()?;

    let help = SubmenuBuilder::new(app, s.help)
        .item(&shortcuts)
        .item(&sample);
    #[cfg(not(target_os = "macos"))]
    let help = help.separator().item(&check_updates).item(&about);
    let help = help.build()?;

    #[cfg(target_os = "macos")]
    let builder = {
        let app_menu = SubmenuBuilder::new(app, "Leve").item(&about);
        // Na Mac App Store a loja atualiza, e o sandbox não deixa instalar comando fora do app.
        #[cfg(not(feature = "mas"))]
        let app_menu = app_menu.item(&check_updates);
        let app_menu = app_menu.separator().item(&preferences);
        #[cfg(not(feature = "mas"))]
        let app_menu = app_menu.item(&item("install-cli", s.install_cli)?);
        let app_menu = app_menu
            .separator()
            .services_with_text(s.services)
            .separator()
            .hide_with_text(s.hide)
            .hide_others_with_text(s.hide_others)
            .show_all_with_text(s.show_all)
            .separator()
            .quit_with_text(s.quit)
            .build()?;
        MenuBuilder::new(app).item(&app_menu)
    };
    #[cfg(not(target_os = "macos"))]
    let builder = MenuBuilder::new(app);
    let menu = builder
        .item(&file)
        .item(&edit)
        .item(&view)
        .item(&go)
        .item(&help)
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}

/// Atalho de passo: segurar a tecla continua andando.
#[cfg(any(windows, test))]
pub fn repeats(id: &str) -> bool {
    matches!(id, "zoom-in" | "zoom-out" | "next-change" | "prev-change")
}

/// Atalho vindo do WebView (`accel.rs`): item desligado não dispara, como no acelerador nativo.
#[cfg(windows)]
pub fn on_shortcut(app: &AppHandle, id: &str) {
    if id == "save" {
        let state = app.state::<AppState>();
        let item = state.save_item.lock().unwrap();
        if !item
            .as_ref()
            .is_some_and(|i| i.is_enabled().unwrap_or(false))
        {
            return;
        }
    }
    on_menu(app, id.to_string());
}

pub fn on_menu(app: &AppHandle, id: String) {
    // Fechar janela fica no Rust (sem permissão de janela no frontend); ⌘W é da aba.
    if id == "close-window" {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.close();
        }
        return;
    }
    if id.starts_with("style-") || id.starts_with("width-") || id.starts_with("font-") {
        check_view_item(&app.state::<AppState>(), &id);
    }
    let _ = app.emit("menu", id);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> MenuState {
        MenuState {
            style: "livro".into(),
            width: "wide".into(),
            font: "auto".into(),
            remote: true,
            hidden: false,
            save: false,
        }
    }

    #[test]
    fn todo_atalho_vira_tecla_e_sem_repetir() {
        for (id, accel) in ACCELERATORS {
            let (vk, ctrl, shift, alt) =
                parse_accelerator(accel).unwrap_or_else(|| panic!("{id}: {accel}"));
            assert!(ctrl, "{id}: atalho sem Ctrl seria digitação");
            assert!(!alt, "{id}: Ctrl+Alt é o AltGr no Windows");
            assert_eq!(shortcut_for(vk, ctrl, shift, alt), Some(*id), "{accel}");
            // No US o caractere da tecla é o do próprio atalho: casar por ele dá o mesmo item.
            let ch = punctuation(accel)
                .or_else(|| char::from_u32(vk).filter(char::is_ascii_alphanumeric));
            assert_eq!(
                shortcut_for_key(vk, ch, ctrl, shift, alt),
                Some(*id),
                "{accel}"
            );
            assert_eq!(shortcut_for_key(vk, None, ctrl, shift, alt), Some(*id));
        }
    }

    #[test]
    fn todo_atalho_com_shift_sobre_pontuacao_tem_keyval_do_gtk() {
        for (id, accel) in ACCELERATORS {
            let parts: Vec<&str> = accel.split('+').collect();
            let key = parts.last().unwrap();
            let pontuacao = key.len() == 1 && !key.as_bytes()[0].is_ascii_alphanumeric();
            // Só `=`, `-`, `,` e `/` sem Shift: o nível 0 é o que o GTK compara.
            assert_eq!(
                parts.contains(&"Shift") && pontuacao,
                shifted_keyval(accel).is_some(),
                "{id}: {accel}"
            );
        }
        assert_eq!(
            gtk_shifted(),
            vec![("next-tab", "braceright"), ("prev-tab", "braceleft")]
        );
    }

    #[test]
    fn tecla_do_windows_acha_o_item_certo() {
        assert_eq!(shortcut_for(0x4C, true, true, false), Some("cycle-theme"));
        assert_eq!(shortcut_for(0x4F, true, false, false), Some("open"));
        assert_eq!(shortcut_for(0x4F, true, true, false), Some("open-folder"));
        assert_eq!(shortcut_for(0xBB, true, false, false), Some("zoom-in"));
        assert_eq!(shortcut_for(0xDD, true, true, false), Some("next-tab"));
        assert_eq!(shortcut_for(0x28, true, true, false), Some("next-change"));
        // Sem Ctrl é digitação; Ctrl+A, Ctrl+C e Ctrl+V ficam com a caixa de texto; AltGr não casa.
        assert_eq!(shortcut_for(0x4F, false, false, false), None);
        assert_eq!(shortcut_for(0x41, true, false, false), None);
        assert_eq!(shortcut_for(0x43, true, false, false), None);
        assert_eq!(shortcut_for(0x56, true, false, false), None);
        assert_eq!(shortcut_for(0x4F, true, false, true), None);
    }

    // VK das teclas de pontuação (US: VK_OEM_4 = `[`, VK_OEM_6 = `]`).
    const OEM_4: u32 = 0xDB;
    const OEM_5: u32 = 0xDC;
    const OEM_6: u32 = 0xDD;

    #[test]
    fn us_casa_colchetes_pelo_caractere() {
        let k = |vk, ch, shift| shortcut_for_key(vk, Some(ch), true, shift, false);
        assert_eq!(k(OEM_4, '[', false), Some("back"));
        assert_eq!(k(OEM_6, ']', false), Some("forward"));
        assert_eq!(k(OEM_6, ']', true), Some("next-tab"));
        assert_eq!(k(OEM_4, '[', true), Some("prev-tab"));
    }

    /// #111: no ABNT2 a tecla de `[` dá VK_OEM_6 (o `]` do US) e a de `]` dá VK_OEM_5. Pelo VK,
    /// Ctrl+[ avançava, Ctrl+] não fazia nada e Ctrl+Shift+[ ia para a aba seguinte.
    #[test]
    fn abnt2_casa_colchetes_pelo_caractere_e_nao_pelo_vk() {
        let k = |vk, ch, shift| shortcut_for_key(vk, Some(ch), true, shift, false);
        assert_eq!(k(OEM_6, '[', false), Some("back"));
        assert_eq!(k(OEM_5, ']', false), Some("forward"));
        assert_eq!(k(OEM_5, ']', true), Some("next-tab"));
        assert_eq!(k(OEM_6, '[', true), Some("prev-tab"));
        // A barra do ABNT2 fica na tecla extra (VK_ABNT_C1), fora do VK do US.
        assert_eq!(k(0xC1, '/', false), Some("shortcuts"));
    }

    /// AltGr é Ctrl+Alt: digita (AltGr+Q = `/`, AltGr+W = `?` no ABNT2) e nunca vira atalho.
    #[test]
    fn altgr_nunca_casa() {
        let altgr = |vk, ch| shortcut_for_key(vk, ch, true, false, true);
        assert_eq!(altgr(OEM_6, Some('[')), None);
        assert_eq!(altgr(OEM_5, Some(']')), None);
        assert_eq!(altgr(0x51, Some('Q')), None);
        assert_eq!(altgr(0x57, Some('W')), None);
        assert_eq!(altgr(OEM_6, None), None);
        assert_eq!(shortcut_for_key(OEM_6, Some('['), true, true, true), None);
    }

    #[test]
    fn letra_digito_e_seta_seguem_o_vk() {
        // Num layout cirílico a tecla do W imprime `Ц`: continua Ctrl+W.
        assert_eq!(
            shortcut_for_key(0x57, Some('Ц'), true, false, false),
            Some("close-tab")
        );
        assert_eq!(
            shortcut_for_key(0x30, Some('à'), true, false, false),
            Some("zoom-reset")
        );
        assert_eq!(
            shortcut_for_key(0x28, None, true, true, false),
            Some("next-change")
        );
        // Ctrl+A, Ctrl+C e Ctrl+V ficam com a caixa de texto.
        assert_eq!(shortcut_for_key(0x41, Some('A'), true, false, false), None);
        // AZERTY: a tecla do 6 imprime `-`, e Ctrl+6 não é Ctrl+- (zoom-out).
        assert_eq!(shortcut_for_key(0x36, Some('-'), true, false, false), None);
    }

    /// O teclado numérico não casa pelo caractere: antes nenhuma dessas teclas era atalho.
    #[test]
    fn teclado_numerico_nao_vira_atalho() {
        let k = |vk, ch| shortcut_for_key(vk, Some(ch), true, false, false);
        assert_eq!(k(0x6D, '-'), None); // VK_SUBTRACT
        assert_eq!(k(0x6F, '/'), None); // VK_DIVIDE
        assert_eq!(k(0x6E, ','), None); // VK_DECIMAL num layout de vírgula
        assert_eq!(k(0xC2, ','), None); // VK_ABNT_C2, o separador do numérico do ABNT2
    }

    /// Só as teclas OEM de pontuação da documentação (Virtual-Key Codes, mais `VK_ABNT_C1` do
    /// `kbd.h`) casam pelo caractere: uma tecla que imprime `/` só vira Ctrl+/ se estiver nesta lista
    /// (ou for o próprio VK do `/` do US, que está nela).
    #[test]
    fn so_tecla_oem_de_pontuacao_casa_pelo_caractere() {
        let oem: Vec<u32> = (0xBA..=0xC0)
            .chain([0xC1])
            .chain(0xDB..=0xDF)
            .chain([0xE2])
            .collect();
        for vk in 0..=0xFFu32 {
            assert_eq!(
                shortcut_for_key(vk, Some('/'), true, false, false) == Some("shortcuts"),
                oem.contains(&vk),
                "VK 0x{vk:02X}"
            );
        }
    }

    #[test]
    fn pontuacao_sem_atalho_e_sem_caractere_cai_no_vk() {
        // Sem caractere (o Windows não disse), o VK do US, como antes.
        assert_eq!(
            shortcut_for_key(OEM_6, None, true, false, false),
            Some("forward")
        );
        // Alemão: a tecla de VK_OEM_PLUS imprime `+`, que não é atalho; segue Ctrl+= pelo VK.
        assert_eq!(
            shortcut_for_key(0xBB, Some('+'), true, false, false),
            Some("zoom-in")
        );
        // Sem Ctrl é digitação.
        assert_eq!(
            shortcut_for_key(OEM_5, Some(']'), false, false, false),
            None
        );
    }

    #[test]
    fn so_atalho_de_passo_repete_com_a_tecla_presa() {
        for id in ["zoom-in", "zoom-out", "next-change", "prev-change"] {
            assert!(accelerator(id).is_some() && repeats(id), "{id}");
        }
        for id in [
            "close-tab",
            "close-window",
            "open",
            "quick-open",
            "cycle-theme",
        ] {
            assert!(!repeats(id), "{id}");
        }
    }

    /// A forma que `syncMenu` (src/main.ts) manda; campo que falte falha aqui.
    #[test]
    fn le_o_estado_que_o_frontend_manda() {
        let m: MenuState = serde_json::from_str(
            r#"{"style":"terminal","width":"narrow","font":"mono","remote":false,"hidden":true,"save":true}"#,
        )
        .unwrap();
        assert!(is_checked("style-terminal", &m));
        assert!(is_checked("width-narrow", &m));
        assert!(is_checked("font-mono", &m));
        assert!(is_checked("show-hidden", &m));
        assert!(!is_checked("remote-auto", &m));
        assert!(m.save);
    }

    #[test]
    fn marca_o_item_de_cada_grupo() {
        let m = state();
        assert!(is_checked("style-livro", &m));
        assert!(!is_checked("style-github", &m));
        assert!(is_checked("width-wide", &m));
        assert!(!is_checked("width-normal", &m));
        assert!(is_checked("font-auto", &m));
        assert!(!is_checked("font-mono", &m));
    }

    #[test]
    fn liga_desliga_seguem_o_proprio_campo() {
        let m = state();
        assert!(is_checked("remote-auto", &m));
        assert!(!is_checked("show-hidden", &m));
    }

    #[test]
    fn valor_ou_id_desconhecido_nao_marca() {
        let mut m = state();
        m.style = "sumiu".into();
        assert!(!is_checked("style-github", &m));
        assert!(!is_checked("outro", &m));
        assert!(!is_checked("outro-livro", &m));
    }
}
