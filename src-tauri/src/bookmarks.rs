//! Variante da Mac App Store (feature `mas`): o App Sandbox só mantém o acesso a um arquivo escolhido
//! pelo leitor enquanto o app está aberto. Para Recentes, abas e pasta voltarem depois de reabrir, cada
//! concessão guarda um security-scoped bookmark em `bookmarks.json`, ao lado de `grants.json`. Quem
//! autoriza continua sendo a lista de `grants.rs`; o bookmark só devolve o acesso que o sistema tirou.
//! Por quê: docs/decisoes.md, "Mac App Store: a mesma base, com sandbox".

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use objc2_foundation::{
    NSData, NSString, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions,
};

use crate::grants::canonical;

/// caminho concedido → bookmark em base64.
type Saved = BTreeMap<String, String>;

static SAVED: Mutex<Saved> = Mutex::new(BTreeMap::new());

fn file_for(grants: &Path) -> PathBuf {
    grants.with_file_name("bookmarks.json")
}

fn create(path: &Path) -> Option<String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?));
    let data = url
        .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
            NSURLBookmarkCreationOptions::WithSecurityScope,
            None,
            None,
        )
        .ok()?;
    Some(STANDARD.encode(data.to_vec()))
}

/// Reabre o acesso e o mantém até o app fechar. `false` se o arquivo sumiu, foi para outro caminho
/// (a concessão é do caminho antigo) ou o bookmark venceu: `sync` cria outro se ainda houver acesso.
fn resume(path: &str, encoded: &str) -> bool {
    let Ok(bytes) = STANDARD.decode(encoded) else {
        return false;
    };
    let mut stale = objc2::runtime::Bool::NO;
    // SAFETY: `stale` vive até o fim da chamada, que só escreve nele.
    let url = unsafe {
        NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
            &NSData::with_bytes(&bytes),
            NSURLBookmarkResolutionOptions::WithSecurityScope,
            None,
            &mut stale,
        )
    };
    let Ok(url) = url else {
        return false;
    };
    // SAFETY: sem `stopAccessing…` de propósito: o acesso vale até o processo acabar.
    if !unsafe { url.startAccessingSecurityScopedResource() } || stale.as_bool() {
        return false;
    }
    url.path()
        .and_then(|p| canonical(&p.to_string()).ok())
        .is_some_and(|p| p == Path::new(path))
}

/// Antes de ler `grants.json`: sem o acesso de volta, os caminhos pareceriam apagados.
pub fn restore(grants: &Path) {
    let saved: Saved = std::fs::read_to_string(file_for(grants))
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default();
    // Pastas e arquivos independentes: um que falha não impede os outros.
    *SAVED.lock().unwrap() = saved
        .into_iter()
        .filter(|(path, data)| resume(path, data))
        .collect();
}

/// Acompanha `grants.json`: cria o que falta e apaga o que saiu da lista. Arquivo de dentro de uma
/// pasta concedida não precisa de bookmark próprio.
pub fn sync(grants: &Path, files: &[PathBuf], folders: &[PathBuf]) {
    let mut saved = SAVED.lock().unwrap();
    let before = saved.clone();
    let wanted: BTreeMap<String, &PathBuf> = folders
        .iter()
        .chain(
            files
                .iter()
                .filter(|f| !folders.iter().any(|d| f.starts_with(d))),
        )
        .map(|p| (p.to_string_lossy().into_owned(), p))
        .collect();
    saved.retain(|path, _| wanted.contains_key(path));
    for (key, path) in wanted {
        if !saved.contains_key(&key)
            && let Some(data) = create(path)
        {
            saved.insert(key, data);
        }
    }
    if *saved != before
        && let Ok(json) = serde_json::to_string(&*saved)
    {
        let _ = std::fs::write(file_for(grants), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmark_vai_e_volta_so_para_o_mesmo_caminho() {
        let t = std::env::temp_dir().join(format!("leve-bookmark-{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        let t = canonical(&t.to_string_lossy()).unwrap();
        let doc = t.join("a.md");
        std::fs::write(&doc, "# a").unwrap();
        let grants = t.join("grants.json");
        let saved = || -> Saved {
            serde_json::from_str(&std::fs::read_to_string(file_for(&grants)).unwrap()).unwrap()
        };

        sync(&grants, std::slice::from_ref(&doc), &[]);
        let key = doc.to_string_lossy().into_owned();
        let data = saved()[&key].clone();
        assert!(resume(&key, &data));
        assert!(
            !resume("/outro/a.md", &data),
            "vale só para o caminho concedido"
        );
        assert!(!resume(&key, "não é base64"));

        // Pasta concedida cobre o arquivo; concessão esquecida apaga o bookmark.
        sync(&grants, &[doc], std::slice::from_ref(&t));
        assert_eq!(
            saved().into_keys().collect::<Vec<_>>(),
            [t.to_string_lossy()]
        );
        sync(&grants, &[], &[]);
        assert!(saved().is_empty());
        let _ = std::fs::remove_dir_all(&t);
    }
}
