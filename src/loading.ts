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
  seq: number;
}

export class LoadGate<T> {
  private seq = 0;
  private painted = 0;

  /** Começa uma carga. Só navegação na própria aba (link, voltar, troca de aba) aposenta a anterior. */
  start(tab: T | null, reload: string | null = null): Ticket<T> {
    if (tab && reload === null) this.seq++;
    return { tab, reload, seq: this.seq };
  }

  /** Depois de ler: a carga ainda é a que o leitor quer ver? */
  wanted(t: Ticket<T>, active: T | null, shown: string | null): boolean {
    if (!t.tab) return true;
    return t.tab === active && t.seq === this.seq && (t.reload === null || t.reload === shown);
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
