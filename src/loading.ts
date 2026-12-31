/**
 * Quem ainda pode desenhar: ler o documento e resolver imagens são esperas, e no meio delas o leitor
 * troca de aba, segue outro link ou o arquivo é salvo. Sem conferir na volta, a resposta velha gravava
 * o caminho de um documento na aba de outro e punha os pós-processos dele no texto errado.
 * Por quê: docs/decisoes.md, "Uma carga velha não desenha". Sem DOM: `main.ts` pergunta e age.
 */
export interface Ticket<T> {
  /** Aba em que a carga começou; `null` = abre em aba nova (não depende da ativa). */
  tab: T | null;
  /** Recarga: caminho que estava na tela. Perde para qualquer navegação, e nunca a cancela. */
  reload: string | null;
  /** Pedido "em aba nova"; `false` com `tab` nulo = navegação começada com a tela vazia. */
  fresh: boolean;
  seq: number;
  order: number;
}

/** Onde a carga desenha: na aba ativa, em aba nova, em aba nova sem tomar a tela, ou em lugar nenhum. */
export type Place = "here" | "new" | "background" | "drop";

export class LoadGate<T> {
  /** Navegações na própria aba. */
  private seq = 0;
  /** Tudo que o leitor pediu para ver, aba nova inclusive: a última é quem fica na tela. */
  private order = 0;
  private painted = 0;

  /** Começa uma carga. Só navegação na própria aba (link, voltar, troca de aba) aposenta a anterior. */
  start(tab: T | null, reload: string | null = null, fresh = tab === null): Ticket<T> {
    if (reload === null) {
      this.order++;
      if (tab) this.seq++;
    }
    return { tab, reload, fresh, seq: this.seq, order: this.order };
  }

  /** Nada foi pedido depois desta carga. */
  latest(t: Ticket<T>): boolean {
    return t.order === this.order;
  }

  /** Depois de ler: onde a carga desenha, se ainda desenha. */
  place(t: Ticket<T>, active: T | null, shown: string | null): Place {
    if (t.tab) return t.tab === active && t.seq === this.seq && (t.reload === null || t.reload === shown) ? "here" : "drop";
    // Tela vazia: mostra o que chegar; o último pedido ainda vem por cima.
    if (!active) return "new";
    if (t.fresh) return this.latest(t) ? "new" : "background";
    return this.latest(t) ? "here" : "drop";
  }

  /** O conteúdo da tela foi trocado (ou esvaziado): devolve a marca de quem trocou. */
  paint(): number {
    return ++this.painted;
  }

  /** Depois de uma espera com o documento na tela: ele ainda é o mesmo? */
  onScreen(mark: number): boolean {
    return mark === this.painted;
  }
}
