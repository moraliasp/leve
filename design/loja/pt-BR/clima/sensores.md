# Leitura dos sensores

A placa lê os sensores a cada minuto e descarta valores fora da faixa esperada.

```python
from dataclasses import dataclass

@dataclass
class Leitura:
    temperatura: float  # °C
    umidade: float      # %

def valida(l: Leitura) -> bool:
    """Descarta leituras impossíveis."""
    return -20 <= l.temperatura <= 60 and 0 <= l.umidade <= 100
```

## Faixas aceitas

| Medida | Mínimo | Máximo | Unidade |
| :-- | --: | --: | :-- |
| Temperatura | −20 | 60 | °C |
| Umidade | 0 | 100 | % |
| Chuva | 0 | 120 | mm/h |

## Envio

```json
{ "estacao": "quintal", "temperatura": 23.4, "umidade": 61 }
```
