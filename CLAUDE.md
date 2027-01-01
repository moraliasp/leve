# Leve

Visualizador de Markdown em Tauri 2. Frontend vanilla TS em `src/`, Rust em `src-tauri/src/` (`lib.rs` tem `run()` e `AppState`). Da Moralia, licença MIT (`LICENSE`); nome, logo e marca fora da licença. O app se chamava mdview: as chaves do localStorage são `leve.*`, e `migrateLegacyKeys` (`src/prefs.ts`) renomeia as `mdview.*` antigas ao carregar.

## Docs donos

- [`docs/decisoes.md`](docs/decisoes.md): por que as coisas são como são. Leia antes de mudar algo que está lá; decisão estrutural nova (ou mudada) entra lá no mesmo PR.
- [`docs/arquitetura.md`](docs/arquitetura.md): mapa do código por área (arquivos, símbolos, chaves `leve.*`, fluxos). Leia a seção da área antes de mexer nela e atualize no mesmo PR.
- [`docs/publicar-pacotes.md`](docs/publicar-pacotes.md): Homebrew, winget, npm (`npx leve.md`) e Flathub. Publicar é do dono, à mão (o manifesto e o PR do Flathub também: política de IA do Flathub).
- [`docs/mac-app-store.md`](docs/mac-app-store.md): pacote e envio à Mac App Store. Enviar é do dono.
- [`docs/assinatura.md`](docs/assinatura.md) e [`docs/seguranca-repo.md`](docs/seguranca-repo.md): antes de tocar em assinatura, chave do atualizador, environment `release` ou ruleset.

## Comandos e gates

- Gates antes de commitar: `pnpm build` (tsc + vite), `pnpm test` (vitest: funções puras + golden de `docs/exemplo.md`, snapshot em `tests/__snapshots__`), e `cargo check`/`cargo fmt --check`/`cargo test` em `src-tauri`. Mudou o render de propósito: `pnpm test -u` e revisar o diff do snapshot.
- Variante da Mac App Store (feature `mas`, só macOS, fora do CI): mexeu em `grants.rs`, menu ou atualização, rode também `cargo clippy --all-targets --features mas -- -D warnings` e `cargo test --features mas`. Prova no sandbox: `scripts/build-mas.sh --teste`.
- Auditoria: `scripts/audit.sh` (`pnpm audit --prod` + `cargo audit`) roda no job `audit` do CI (aviso, fora do ruleset) e do `release.yml` (barra a tag). Exceção só com motivo em `docs/decisoes.md`.
- Orçamento de tamanho: `pnpm size` depois do `pnpm build` (também no CI) mede `dist/` contra `ORCAMENTO` em `scripts/tamanho.mjs` (total, total gzip, chunk de abertura JS + CSS do `index.html`, maior arquivo). Subir um limite é decisão consciente no mesmo PR, com o motivo no commit/PR; baixou de verdade (ex.: saiu uma dependência), baixe o limite junto.
- Prova de runtime: `pnpm tauri dev -- -- docs/exemplo.md` (ou o modo navegador, `pnpm exec vite` + `?file=/docs/exemplo.md`, onde `window.leveActions` expõe as ações do menu) e conferir recarga ao salvar, sumário, busca, mermaid.
- E2E (Windows e Linux, `tests/e2e/`, fora do vitest): `gh workflow run e2e.yml -f sistemas=ambos` (só depois do merge); em branch `leve/e2e/**` o `push` dispara sozinho; também roda na tag, e o `release.yml` só publica com ele verde. Instalar: `pnpm install --dir tests/e2e --ignore-workspace --frozen-lockfile`; não mexer no `pnpm-lock.yaml` da raiz por causa disso. Seletor por id e atributo, nunca por texto.
- Pacote Linux sem tag: `gh workflow run ci.yml --ref <branch>` (job `bundle-linux`); Flatpak: o mesmo com `-f pacote=flatpak`. Instalador Windows local: `pnpm build:windows` (só NSIS `.exe`).
- Release: `pnpm version:set X.Y.Z` (também põe o `<release>` no metainfo do Flatpak; acerte a data se a tag sair outro dia), `CHANGELOG.md`, PR, e tag `vX.Y.Z` na `main` (`vX.Y.Z-rc.N` = pre-release). O `release.yml` deixa a release em rascunho. Depois de publicar: `pnpm comparativo --buscar` e PR.
- Ícone do app: fonte é `design/icon.svg`; regerar com `swift scripts/rasterize-icon.swift design/icon.svg design/icon-1024.png 1024` (`qlmanage` pinta o fundo de branco) e depois `pnpm tauri icon design/icon-1024.png`, apagando `src-tauri/icons/{android,ios}` que ele cria.

## Invariantes (detalhe de cada um em `docs/arquitetura.md`)

Segurança:

- O Rust só lê caminho concedido (`grant`/`granted` em `src-tauri/src/grants.rs`) e só concede por origem legítima (diálogo no Rust, SO/argv, drop, relativo a documento já concedido). Comando novo que recebe caminho passa por aí; o frontend nunca escolhe destino de escrita nem manda executável ou argumento.
- Caminho canônico só por `canonical` (`grants.rs`), nunca `std::fs::canonicalize` direto.
- Imagens: `allow_assets` libera arquivo por arquivo no asset protocol, nunca a pasta.
- A janela nunca navega para fora; link externo sai só por `open_external`. `form`, `dialog`, `command`/`commandfor` e `popover` são proibidos no sanitize.
- `build.removeUnusedCommands` ligado: chamada nova de plugin no frontend = permissão em `src-tauri/capabilities` junto, com prova no app empacotado (`tauri dev` ainda tem o comando).
- Conteúdo remoto bloqueado por padrão (`stripRemote`, `src/remote.ts`): a allowlist usa `new URL`; não trocar por regex.
- Leitura de documento por `read_text_file` (`doc.rs`); não voltar para `read_to_string`. Clipboard só por `read_clipboard` no Rust, sem plugin.
- A chave privada do atualizador nunca entra no repositório; `createUpdaterArtifacts` fica desligado no `tauri.conf.json` (o `release.yml` liga por `--config`).

Frontend:

- Atalhos vivem no menu nativo (`ACCELERATORS` em `menu.rs`) e disparam o evento `menu`; não duplicar como keydown. Sem Ctrl+Alt (é o AltGr). Rótulos de atalho saem de `src/shortcuts.ts`; nunca escrever ⌘ fixo em texto.
- Todo texto de interface sai de `src/i18n.ts` (`t("chave")`) ou `src-tauri/src/i18n.rs`; texto novo entra em pt-BR e inglês.
- `main.ts` guarda estado e efeitos; decisão pura vai em módulo testado (regra nova de aba em `src/tabs.ts`, não em `main.ts`). Tela rara vem por `import()`.
- Uma fonte por preferência: chaves em `src/prefs.ts`; tela e menu chamam as mesmas `actions`. O formato de `leve.tabs` não muda sem ler o antigo.
- Recarregar é `reloadCurrent`; não chamar `loadDoc` direto para isso.
- Realce de código é pós-render (`src/highlight.ts`): não voltar para dentro do markdown-it nem trocar a fila por IntersectionObserver.
- Pós-processo novo não acrescenta nem tira filho de topo de `#content`.
- Cor nova no documento é token (`--md-*`/`--hl-*`), nunca fixa; cor de texto e estilo novo passam por `node scripts/contraste.mjs`. CSS do documento vai em `src/document.css`, não em `styles.css`.
- Erro de render é visível ao leitor (`renderErrorBlock`), nada só no console; `catch` que só faz `console.warn` precisa de motivo.
- Ícones de interface só Lucide, via `src/icons.ts`; não usar ícones copiados de outros produtos.
- Teclado no WebKit do macOS: Tab ignora botão e link sem `tabindex` explícito (`keepTabbable`, `src/a11y.ts`, põe em todo controle); prova de teclado no app de dev, não só no navegador.
- Comparativo do README (`docs/comparativo.json` → `scripts/comparativo.mjs`): nunca editar à mão o trecho entre marcadores nem os SVGs.
