/**
 * Exportar HTML e Copiar como HTML: a sheet `#export` e os efeitos em volta de `export.ts`. Vem sob
 * demanda (`import()` em `main.ts`): o clique no botão da sheet só existe com o módulo já carregado,
 * então a cópia continua dentro do gesto. Gravar é só pelo diálogo do Rust.
 */
import { invoke } from "@tauri-apps/api/core";
import { copyText } from "./code";
import { $ } from "./dom";
import type { ExportResult } from "./export";
import { type ExportDoc, type ExportHost, oversizedNotice, readExportImages } from "./export-ui";
import { highlightAll } from "./highlight";
import { lang, t } from "./i18n";
import { isLargeDoc } from "./limits";
import { renderMath } from "./math";
import { isOn, setOn } from "./prefs";
import { renderMermaid } from "./render";
import * as theme from "./theme";

/** Sheet `#export` aberta para gravar arquivo ou para copiar; o botão principal decide. */
let exportMode: "file" | "copy" = "file";

/** Abre a sheet com a opção dos links `.md`. Nada é montado até o leitor confirmar. */
export function openExport(h: ExportHost, mode: "file" | "copy"): void {
  if (!h.currentDoc()) {
    h.flash(t("export.noDoc"), true);
    return;
  }
  wireExport(h);
  exportMode = mode;
  $("export-title").textContent = t(mode === "copy" ? "export.copyTitle" : "export.title");
  $("export-ok").textContent = t(mode === "copy" ? "export.copy" : "export.ok");
  $<HTMLInputElement>("export-md-links").checked = isOn("exportMdLinks");
  $<HTMLDialogElement>("export").showModal();
}

/**
 * Monta o HTML a partir de um clone do documento desenhado: realce completo (fora do modo grande),
 * Mermaid redesenhado no tema claro se a página está no escuro ou ainda não terminou, KaTeX pendente,
 * CSS claro com as fontes usadas e imagens locais embutidas. A página não é tocada.
 */
async function buildExport(h: ExportHost, doc: ExportDoc): Promise<ExportResult> {
  const [ex, { exportCss }] = await Promise.all([import("./export"), import("./export-css")]);
  const root = ex.cloneContent(h.contentEl);
  if (!isLargeDoc(doc.content)) await highlightAll(root);
  const unrendered = Array.from(root.querySelectorAll("pre.mermaid")).some((p) => !p.querySelector("svg") && !p.classList.contains("has-error"));
  if (theme.isDark() || unrendered) await renderMermaid(root, false);
  await renderMath(root);
  const [css, images] = await Promise.all([
    exportCss(root, h.docStyle()),
    readExportImages(h, doc.dir, ex.localImageRels(root), ex.EXPORT_IMAGE_MAX_BYTES),
  ]);
  const mdLinks = isOn("exportMdLinks") ? "html" : "text";
  return ex.buildExportHtml(root, { fileName: doc.name, lang: lang(), css, mdLinks, images });
}

/** Grava pelo diálogo nativo do Rust (`save_html`): o frontend manda o documento de origem e o HTML, nunca o destino. */
async function saveExport(h: ExportHost, doc: ExportDoc, pending: Promise<ExportResult>): Promise<void> {
  try {
    const { html, oversized } = await pending;
    let saved: string | null;
    if (h.tauri) saved = await invoke<string | null>("save_html", { doc: doc.path, html });
    else {
      // Modo navegador: download do arquivo, para a prova manual.
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([html], { type: "text/html" }));
      a.download = doc.name.replace(/\.[^.]+$/, "") + ".html";
      a.click();
      URL.revokeObjectURL(a.href);
      saved = a.download;
    }
    if (!saved) return;
    h.flash([t("export.saved", { path: saved }), oversizedNotice(oversized)].filter(Boolean).join(" · "), false, oversized > 0);
  } catch (e) {
    h.flash(t("export.failed", { error: String(e) }), true);
  }
}

/**
 * Copia o HTML como texto. Chamada dentro do clique do botão da sheet: o WebKit só aceita escrever
 * na área de transferência com um gesto do leitor, e o `ClipboardItem` com promessa segura o gesto
 * enquanto o HTML é montado. Sem `ClipboardItem`, `copyText` (Clipboard API ou `execCommand`).
 */
async function copyExport(h: ExportHost, pending: Promise<ExportResult>): Promise<void> {
  try {
    let copied = false;
    if (typeof ClipboardItem !== "undefined" && navigator.clipboard?.write) {
      const blob = pending.then((r) => new Blob([r.html], { type: "text/plain" }));
      // Recusa (permissão negada pelo WebView) cai no caminho de `copyText`.
      copied = await navigator.clipboard.write([new ClipboardItem({ "text/plain": blob })]).then(
        () => true,
        () => false,
      );
    }
    if (!copied) await copyText((await pending).html);
    const { oversized } = await pending;
    h.flash([t("export.copied"), oversizedNotice(oversized)].filter(Boolean).join(" · "), false, oversized > 0);
  } catch (e) {
    h.flash(t("export.failed", { error: String(e) }), true);
  }
}

let wired = false;

function wireExport(h: ExportHost): void {
  if (wired) return;
  wired = true;
  $("export-ok").addEventListener("click", () => {
    setOn("exportMdLinks", $<HTMLInputElement>("export-md-links").checked);
    const doc = h.currentDoc();
    if (!doc) return;
    const pending = buildExport(h, doc);
    if (exportMode === "copy") void copyExport(h, pending);
    else void saveExport(h, doc, pending);
  });
}
