/**
 * Minúsculas sem mudar o comprimento, para o índice achado valer no texto original: `toLowerCase`
 * devolve duas unidades para "İ", e o trecho marcado saía deslocado ou além do fim do nó.
 */
export function foldCase(s: string): string {
  const low = s.toLowerCase();
  if (low.length === s.length) return low;
  let out = "";
  for (const c of s) {
    const l = c.toLowerCase();
    out += l.length === c.length ? l : c;
  }
  return out;
}
