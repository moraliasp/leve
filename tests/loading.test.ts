import { describe, expect, it } from "vitest";
import { foldCase } from "../src/fold";
import { LoadGate } from "../src/loading";

const A = { id: "A" };
const B = { id: "B" };

describe("LoadGate", () => {
  it("troca de aba durante a leitura: a resposta da aba anterior não desenha", () => {
    const g = new LoadGate<object>();
    const a = g.start(A);
    const b = g.start(B);
    expect(g.wanted(a, B, "/x.md")).toBe(false);
    expect(g.wanted(b, B, "/x.md")).toBe(true);
  });

  it("dois links seguidos na mesma aba: vale o último, em qualquer ordem de resposta", () => {
    const g = new LoadGate<object>();
    const um = g.start(A);
    const dois = g.start(A);
    expect(g.wanted(dois, A, null)).toBe(true);
    expect(g.wanted(um, A, "/dois.md")).toBe(false);
  });

  it("recarga não cancela um link em voo, e perde para ele", () => {
    const g = new LoadGate<object>();
    const link = g.start(A);
    const recarga = g.start(A, "/velho.md");
    expect(g.wanted(link, A, "/velho.md")).toBe(true);
    expect(g.wanted(recarga, A, "/novo.md")).toBe(false);
  });

  it("navegação começada depois aposenta a recarga", () => {
    const g = new LoadGate<object>();
    const recarga = g.start(A, "/a.md");
    g.start(A);
    expect(g.wanted(recarga, A, "/a.md")).toBe(false);
  });

  it("aba nova abre sempre, e fechar a última aba descarta a carga em voo", () => {
    const g = new LoadGate<object>();
    const nova = g.start(null);
    const a = g.start(A);
    expect(g.wanted(nova, A, "/a.md")).toBe(true);
    expect(g.wanted(a, null, null)).toBe(false);
  });

  it("documento trocado no meio dos pós-processos: a marca antiga não vale mais", () => {
    const g = new LoadGate<object>();
    const m = g.paint();
    expect(g.onScreen(m)).toBe(true);
    g.paint();
    expect(g.onScreen(m)).toBe(false);
  });
});

describe("foldCase", () => {
  it("nunca muda o comprimento", () => {
    for (const s of ["Olá MUNDO", "İstanbul İİ fim", "straße", "😀 A"]) expect(foldCase(s)).toHaveLength(s.length);
    expect(foldCase("İ Fim")).toBe("İ fim");
    expect(foldCase("ÁÉ")).toBe("áé");
  });
});
