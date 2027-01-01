# Formulas

## Dew point

The temperature at which air starts to condense, by the Magnus formula:

$$
T_d = \frac{b\,\gamma(T, H)}{a - \gamma(T, H)}, \qquad \gamma(T, H) = \frac{a\,T}{b + T} + \ln\frac{H}{100}
$$

with $a = 17.62$ and $b = 243.12\ °\mathrm{C}$.

## From reading to alert

```mermaid
sequenceDiagram
  participant S as Sensor
  participant P as Board
  participant D as Dashboard
  S->>P: 23.4 °C and 61%
  P->>P: computes the dew point
  P->>D: 15.5 °C
  D-->>P: received
```
