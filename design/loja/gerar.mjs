// Gera as imagens da ficha da Mac App Store em design/loja/<idioma>/.
// Uso: `pnpm exec vite --port 1428 --strictPort` num terminal e, em outro,
//   PLAYWRIGHT_CORE=/caminho/node_modules/playwright-core node design/loja/gerar.mjs [pt-BR|en] [filtro]
// playwright-core fica fora do package.json de propósito: só este script usa. Roda no WebKit, o motor
// do Leve no macOS. As telas são o frontend do Leve de verdade; a moldura da janela é desenhada aqui.
// Precisa do ffmpeg: a loja recusa PNG com canal alfa.
// Medidas e áreas seguras: developer.apple.com/help/app-store-connect/reference/app-information/creative-assets-specifications
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const AQUI = dirname(fileURLToPath(import.meta.url));
const { webkit } = createRequire(import.meta.url)(process.env.PLAYWRIGHT_CORE ?? "playwright-core");
const BASE = process.env.LEVE_URL ?? "http://localhost:1428";
const [soIdioma, filtro = ""] = process.argv.slice(2);

const TXT = {
  "pt-BR": {
    pasta: "clima", doc: "README.md", codigo: "sensores.md", conta: "formulas.md", diario: "caderno.md", boletim: "boletim.md",
    busca: "umidade",
    edita: (s) => s.replace("14 mm em duas horas", "**18 mm** em duas horas").replace("no fim da tarde.", "no fim da tarde.\n\nReforcei a base com mais dois parafusos."),
    titulos: {
      "1-leitura": "Duplo-clique no .md e leia",
      "2-codigo": "Código e tabelas, claro ou escuro",
      "3-formulas": "Diagramas e fórmulas já desenhados",
      "4-mudancas": "Salvou no editor? Veja o que mudou",
      "5-pasta": "A pasta inteira ao lado do texto",
      "6-busca": "Ache qualquer trecho",
      "7-estilos": "Quatro estilos para ler do seu jeito",
      "8-privacidade": "Nada vem da internet sem você pedir",
    },
    arte: { cru: ["# Markdown", "  bom de ler"], titulo: "Markdown<br>bom de ler", itens: ["Tabelas", "Diagramas", "Código"], nos: ["Sensor", "Placa", "Rede?", "Banco", "Cartão"] },
  },
  en: {
    pasta: "weather", doc: "README.md", codigo: "sensors.md", conta: "formulas.md", diario: "journal.md", boletim: "report.md",
    busca: "humidity",
    edita: (s) => s.replace("14 mm in two hours", "**18 mm** in two hours").replace("by late afternoon.", "by late afternoon.\n\nI secured the base with two more screws."),
    titulos: {
      "1-leitura": "Double-click a .md and read",
      "2-codigo": "Code and tables, light or dark",
      "3-formulas": "Diagrams and math, already drawn",
      "4-mudancas": "Saved in your editor? See what changed",
      "5-pasta": "The whole folder beside the text",
      "6-busca": "Find any passage",
      "7-estilos": "Four styles to read your way",
      "8-privacidade": "Nothing loads from the web unless you ask",
    },
    arte: { cru: ["# Markdown,", "  easy to read"], titulo: "Markdown,<br>easy to read", itens: ["Tables", "Diagrams", "Code"], nos: ["Sensor", "Board", "Online?", "Database", "SD card"] },
  },
};

const L = 1180, A = 672; // miolo da janela, em pontos; a barra de título tem 28
const navegador = await webkit.launch();

async function tela(idioma, { docs, prefs = {}, antes, pasta = false, largura = L, altura = A }) {
  const t = TXT[idioma];
  const ctx = await navegador.newContext({ viewport: { width: largura, height: altura }, deviceScaleFactor: 2, locale: idioma });
  await ctx.addInitScript((p) => { for (const [k, v] of Object.entries(p)) localStorage.setItem(`leve.${k}`, v); },
    { lang: idioma, theme: "light", tip: "1", ...prefs });
  const p = await ctx.newPage();
  const raiz = `/design/loja/${idioma}/${t.pasta}`;
  const q = new URLSearchParams(docs.map((d) => ["file", `${raiz}/${d}`]));
  if (pasta) q.set("folder", raiz);
  await p.goto(`${BASE}/?${q}`);
  await p.waitForSelector("#content:not([hidden]) h1");
  await p.waitForLoadState("networkidle");
  await p.waitForTimeout(1500);
  await p.evaluate(() => document.activeElement?.blur()); // sem o anel de foco do teclado
  if (antes) await antes(p, raiz);
  await p.waitForTimeout(600);
  const png = await p.screenshot();
  await ctx.close();
  return `data:image/png;base64,${png.toString("base64")}`;
}

const acao = (p, nome) => p.evaluate((n) => window.leveActions[n](), nome);

const CENAS = {
  "1-leitura": (i) => tela(i, { docs: [TXT[i].doc] }),
  "2-codigo": (i) => tela(i, { docs: [TXT[i].codigo], prefs: { theme: "dark" } }),
  "3-formulas": (i) => tela(i, { docs: [TXT[i].conta] }),
  "4-mudancas": (i) => tela(i, {
    docs: [TXT[i].diario],
    antes: async (p, raiz) => {
      const novo = TXT[i].edita(readFileSync(join(AQUI, i, TXT[i].pasta, TXT[i].diario), "utf8"));
      await p.route(`**${raiz}/${TXT[i].diario}*`, (r) => r.fulfill({ body: novo, contentType: "text/markdown; charset=utf-8" }));
      await acao(p, "reload");
      await p.waitForTimeout(1200);
      await p.evaluate(() => document.activeElement?.blur());
    },
  }),
  "5-pasta": (i) => tela(i, { docs: [TXT[i].diario, TXT[i].codigo, TXT[i].doc], pasta: true }),
  "6-busca": (i) => tela(i, {
    docs: [TXT[i].diario],
    antes: async (p) => { await acao(p, "find"); await p.fill("#find-input", TXT[i].busca); await p.waitForTimeout(500); },
  }),
  "7-estilos": async (i) => [
    await tela(i, { docs: [TXT[i].diario], prefs: { style: "terminal", theme: "dark", toc: "0" }, largura: 760 }),
    await tela(i, { docs: [TXT[i].diario], prefs: { style: "livro", toc: "0" }, largura: 760 }),
  ],
  "8-privacidade": (i) => tela(i, { docs: [TXT[i].boletim] }),
};

const FUNDO = "background:#34134B"; // liso: degradê multiplica o PNG por quatro
const FONTE = "font-family:'Helvetica Neue',Helvetica,Arial,sans-serif";

const janela = (src, largura, escuro) => `
  <div class="janela" style="width:${largura}px;background:${escuro ? "#2b2b2e" : "#ececee"}">
    <div class="topo" style="color:${escuro ? "#ddd" : "#3c3c40"}"><i style="background:#ff5f57"></i><i style="background:#febc2e"></i><i style="background:#28c840"></i><b>Leve</b></div>
    <img src="${src}" width="${largura}">
  </div>`;

function captura(titulo, telas, cena) {
  const par = Array.isArray(telas);
  const corpo = par
    ? `<div style="position:absolute;left:130px;top:0">${janela(telas[0], 760, true)}</div><div style="position:absolute;right:130px;top:0">${janela(telas[1], 760, false)}</div>`
    : `<div style="margin:0 auto;width:${L}px">${janela(telas, L, cena === "2-codigo")}</div>`;
  return `<style>*{margin:0;box-sizing:border-box}body{width:1440px;height:900px;overflow:hidden;${FUNDO};${FONTE}}
    h1{height:165px;display:flex;align-items:center;justify-content:center;color:#F3ECFA;font-size:58px;font-weight:700;letter-spacing:-1.2px}
    .janela{border-radius:11px;overflow:hidden;box-shadow:0 0 0 .5px #0008,0 24px 60px #12041ecc}
    .topo{height:28px;display:flex;align-items:center;gap:8px;padding-left:9px;position:relative;font:13px -apple-system}
    .topo i{width:12px;height:12px;border-radius:6px}.topo b{position:absolute;inset:0;text-align:center;line-height:28px}
    img{display:block}</style><h1>${titulo}</h1><div style="position:relative">${corpo}</div>`;
}

/** Fonte crua à esquerda, a mesma coisa lida à direita. `s` = área segura da Apple; tudo que importa fica nela. */
function arte({ cru, titulo, itens, nos: [n1, n2, n3, n4, n5] }, { l, a, s }) {
  const u = Math.min(s.l / 1646, s.a / 661);
  const meio = s.x + s.l / 2, cy = s.y + s.a / 2;
  const linha = 92 * u;
  const topoCru = cy - 3 * linha;
  const crus = [...cru.map((c) => `<b>${c}</b>`), "", ...itens.map((x) => `<em>- [x]</em> ${x}`)];
  const checks = itens.map((x) => `<li><span><svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg></span>${x}</li>`).join("");
  // Fora da área segura, só clima: a fonte de um diagrama à esquerda, o diagrama à direita.
  const lado = Math.min(s.x * 0.62, a * 0.42);
  const caixa = (x, y, t) => `<rect x="${x - 75}" y="${y - 27}" width="150" height="54" rx="6"/><text x="${x}" y="${y + 8}">${t}</text>`;
  const diagrama = `<svg class="diagrama" viewBox="0 0 400 560" width="${lado}"><g fill="none" stroke="#8d78a3" stroke-width="2.5"><path d="M200 60V120M200 180V232M150 300Q90 340 90 408M250 300Q310 340 310 408"/></g>
    <g fill="#8d78a3"><path d="M193 118h14l-7 14zM193 230h14l-7 14zM83 406h14l-7 14zM303 406h14l-7 14z"/></g>
    <g fill="#F3ECFA" stroke="#B594DE" stroke-width="2.5">${caixa(200, 35, n1)}${caixa(200, 155, n2)}<path d="M200 244 270 290 200 336 130 290z"/><text x="200" y="298">${n3}</text>${caixa(90, 450, n4)}${caixa(310, 450, n5)}</g></svg>`;
  const fonte = ["```mermaid", "flowchart TD", `  A[${n1}] --> B`, `  B[${n2}] --> C`, `  C{${n3}}`, `  C --> D[${n4}]`, `  C --> E[${n5}]`, "```"].join("\n");
  return `<style>*{margin:0;box-sizing:border-box}body{width:${l}px;height:${a}px;overflow:hidden;position:relative;${FUNDO};${FONTE}}
    pre{position:absolute;left:${meio - 790 * u}px;top:${topoCru}px;font:${70 * u}px/${linha}px Menlo,monospace;color:#F3ECFAcc}
    pre b{color:#F3ECFA}pre em{color:#C9A6F2;font-style:normal}
    .folha{position:absolute;left:${meio}px;top:${-80 * u}px;right:${-80 * u}px;bottom:${-80 * u}px;background:#fff;box-shadow:0 0 ${140 * u}px #12041e}
    .lido{position:absolute;left:${meio + 100 * u}px;top:${cy}px;transform:translateY(-50%);color:#1f2328}
    .lido h1{font-size:${146 * u}px;line-height:1.04;letter-spacing:${-4 * u}px;white-space:nowrap}
    ul{list-style:none;padding:0;margin-top:${44 * u}px;font-size:${60 * u}px;line-height:${88 * u}px}
    li{display:flex;align-items:center;gap:${24 * u}px}li span{width:${46 * u}px;height:${46 * u}px;border-radius:${11 * u}px;background:#431A60;padding:${8 * u}px;display:flex}
    .diagrama{position:absolute;left:${(s.x + s.l + l) / 2}px;top:${cy}px;transform:translate(-50%,-46%)}
    .diagrama text{font-size:24px;text-anchor:middle;fill:#1f2328;stroke:none}
    pre.longe{left:${s.x / 2}px;top:${cy}px;transform:translate(-50%,-50%);font-size:${lado * 0.075}px;line-height:1.65;color:#F3ECFA59}
    .ponto{position:absolute;width:${76 * u}px;height:${76 * u}px;border-radius:${19 * u}px;background:#C9A6F2;left:${meio - 38 * u}px;top:${cy - 38 * u}px}</style>
    <pre class="longe">${fonte}</pre><pre>${crus.join("\n")}</pre><div class="folha"></div><div class="lido"><h1>${titulo}</h1><ul>${checks}</ul></div>${diagrama}<div class="ponto"></div>`;
}

const ARTES = {
  header: { l: 3840, a: 1646, s: { x: 1097, y: 493, l: 1646, a: 661 } },
  busca: { l: 3840, a: 2560, s: { x: 836, y: 765, l: 2168, a: 1030 } },
  universal: { l: 5244, a: 2950, s: { x: 1921, y: 660, l: 1402, a: 962 } },
};

async function grava(html, largura, altura, escala, arquivo) {
  const ctx = await navegador.newContext({ viewport: { width: largura, height: altura }, deviceScaleFactor: escala });
  const p = await ctx.newPage();
  await p.setContent(html, { waitUntil: "load" });
  const png = await p.screenshot();
  execFileSync("ffmpeg", ["-v", "error", "-y", "-i", "-", "-pix_fmt", "rgb24", "-compression_level", "9", "-pred", "mixed", arquivo], { input: png });
  await ctx.close();
  console.log(arquivo);
}

const tarefas = [];
for (const idioma of soIdioma ? [soIdioma] : Object.keys(TXT)) {
  const saida = join(AQUI, idioma);
  mkdirSync(saida, { recursive: true });
  for (const [nome, m] of Object.entries(ARTES))
    if (nome.includes(filtro)) tarefas.push(() => grava(arte(TXT[idioma].arte, m), m.l, m.a, 1, join(saida, `${nome}.png`)));
  for (const [cena, faz] of Object.entries(CENAS))
    if (cena.includes(filtro)) tarefas.push(async () => grava(captura(TXT[idioma].titulos[cena], await faz(idioma), cena), 1440, 900, 2, join(saida, `captura-${cena}.png`)));
}
await Promise.all(Array.from({ length: 4 }, async () => { for (let t; (t = tarefas.shift()); ) await t(); }));
await navegador.close();
