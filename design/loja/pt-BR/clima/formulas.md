# Cálculos

## Ponto de orvalho

A temperatura em que o ar começa a condensar, pela fórmula de Magnus:

$$
T_o = \frac{b\,\gamma(T, U)}{a - \gamma(T, U)}, \qquad \gamma(T, U) = \frac{a\,T}{b + T} + \ln\frac{U}{100}
$$

com $a = 17{,}62$ e $b = 243{,}12\ °\mathrm{C}$.

## Da leitura ao alerta

```mermaid
sequenceDiagram
  participant S as Sensor
  participant P as Placa
  participant D as Painel
  S->>P: 23,4 °C e 61%
  P->>P: calcula o ponto de orvalho
  P->>D: 15,5 °C
  D-->>P: recebido
```
