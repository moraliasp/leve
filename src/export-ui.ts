/**
 * Copiar como texto formatado e o que ele divide com a sheet de exportar (`export-sheet.ts`, sob
 * demanda). Fica na abertura porque a cópia começa no gesto do leitor, sem esperar um `import()`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { DocStyle } from "./doc-style";
import type { ImageEmbed } from "./export";
import { t } from "./i18n";
import { isLargeDoc } from "./limits";
import { joinPath } from "./render";

export interface ExportDoc {
  path: string;
  dir: string;
  name: string;
  content: string;
}

export interface ExportHost {
  tauri: boolean;
  flash(msg: string, isError?: boolean, sticky?: boolean): void;
  contentEl: HTMLElement;
  currentDoc(): ExportDoc | null;
  docStyle(): DocStyle;
}

/**
 * Imagens locais do documento como data URI. No app, o Rust lê só o que `allow_assets` já liberaria
 * (pasta de documento concedido, caminho relativo, extensão de imagem) e recusa acima de 5 MB sem ler;
 * no navegador, `fetch` no servidor do Vite.
 */
export async function readExportImages(h: ExportHost, dir: string, rels: string[], max: number): Promise<Record<string, ImageEmbed>> {
  if (rels.length === 0) return {};
  if (h.tauri) return invoke<Record<string, ImageEmbed>>("export_images", { dir, rels });
  const { blobToDataUri } = await import("./export");
  const out: Record<string, ImageEmbed> = {};
  await Promise.all(
    rels.map(async (rel) => {
      out[rel] = { data: null, tooBig: false };
      try {
        const res = await fetch(joinPath(dir, rel));
        const blob = await res.blob();
        if (!res.ok || blob.type.includes("text/html")) return;
        if (blob.size > max) out[rel].tooBig = true;
        else out[rel].data = await blobToDataUri(blob);
      } catch {
        /* fica com o caminho relativo */
      }
    }),
  );
  return out;
}

export function oversizedNotice(n: number): string {
  return n === 0 ? "" : n === 1 ? t("export.oversizedOne") : t("export.oversizedMany", { n });
}

/**
 * Editar › Copiar como texto formatado (Mod+Shift+C): `text/html` com estilo inline + `text/plain`
 * (o Markdown-fonte, ou o texto da seleção) num `ClipboardItem` só. A escrita começa aqui, de forma
 * síncrona, dentro do gesto do leitor; o conteúdo chega pelas promessas, montado por `src/rich.ts`
 * (carregado sob demanda, como o resto: reserva por `execCommand` e aviso).
 */
export function copyRich(h: ExportHost): void {
  const doc = h.currentDoc();
  if (!doc) {
    h.flash(t("rich.noDoc"), true);
    return;
  }
  const sel = window.getSelection();
  const range = sel && !sel.isCollapsed && sel.rangeCount ? sel.getRangeAt(0).cloneRange() : null;
  const rich = import("./rich");
  const job = rich.then((m) =>
    m.richCopyJob({
      content: h.contentEl,
      range,
      source: doc.content,
      large: isLargeDoc(doc.content),
      readImages: (rels, max) => readExportImages(h, doc.dir, rels, max),
    }),
  );
  const write =
    typeof ClipboardItem !== "undefined" && navigator.clipboard?.write
      ? navigator.clipboard.write([
          new ClipboardItem({
            "text/html": job.then((j) => new Blob([j.html], { type: "text/html" })),
            "text/plain": job.then((j) => new Blob([j.plain], { type: "text/plain" })),
          }),
        ])
      : Promise.reject(new Error("ClipboardItem indisponível"));
  rich
    .then((m) => m.finishCopy(job, write))
    .then(
      ({ message, oversized }) => h.flash([message, oversizedNotice(oversized)].filter(Boolean).join(" · "), false, oversized > 0),
      (e) => h.flash(t("rich.failed", { error: String(e) }), true),
    );
}
