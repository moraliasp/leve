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
    expect(g.place(a, B, "/x.md")).toBe("drop");
    expect(g.place(b, B, "/x.md")).toBe("here");
  });

  it("dois links seguidos na mesma aba: vale o último, em qualquer ordem de resposta", () => {
    const g = new LoadGate<object>();
    const um = g.start(A);
    const dois = g.start(A);
    expect(g.place(dois, A, null)).toBe("here");
    expect(g.place(um, A, "/dois.md")).toBe("drop");
  });

  it("recarga não cancela um link em voo, e perde para ele", () => {
    const g = new LoadGate<object>();
    const link = g.start(A);
    const recarga = g.start(A, "/velho.md");
    expect(g.place(link, A, "/velho.md")).toBe("here");
    expect(g.place(recarga, A, "/novo.md")).toBe("drop");
  });

  it("navegação começada depois aposenta a recarga", () => {
    const g = new LoadGate<object>();
    const recarga = g.start(A, "/a.md");
    g.start(A);
    expect(g.place(recarga, A, "/a.md")).toBe("drop");
  });

  it("aba nova lenta não toma a tela de quem foi pedido depois", () => {
    const g = new LoadGate<object>();
    const grande = g.start(null);
    const pequeno = g.start(null);
    expect(g.place(pequeno, A, "/a.md")).toBe("new");
    expect(g.place(grande, B, "/pequeno.md")).toBe("background");
    const outra = g.start(null);
    g.start(A);
    expect(g.place(outra, A, "/a.md")).toBe("background");
  });

  it("recarga não manda a aba nova para o fundo", () => {
    const g = new LoadGate<object>();
    const nova = g.start(null);
    g.start(A, "/a.md");
    expect(g.place(nova, A, "/a.md")).toBe("new");
  });

  it("tela vazia: dois cliques na mesma aba terminam no último, em qualquer ordem", () => {
    const g = new LoadGate<object>();
    const um = g.start(null, null, false);
    const dois = g.start(null, null, false);
    expect(g.place(um, null, null)).toBe("new");
    expect(g.place(dois, A, "/um.md")).toBe("here");
    expect(g.place(dois, null, null)).toBe("new");
    expect(g.place(um, A, "/dois.md")).toBe("drop");
  });

  it("fechar a última aba descarta a carga em voo", () => {
    const g = new LoadGate<object>();
    const a = g.start(A);
    expect(g.place(a, null, null)).toBe("drop");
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
