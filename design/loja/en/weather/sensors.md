# Reading the sensors

The board reads the sensors every minute and drops values outside the expected range.

```python
from dataclasses import dataclass

@dataclass
class Reading:
    temperature: float  # °C
    humidity: float     # %

def is_valid(r: Reading) -> bool:
    """Drop impossible readings."""
    return -20 <= r.temperature <= 60 and 0 <= r.humidity <= 100
```

## Accepted ranges

| Measure | Minimum | Maximum | Unit |
| :-- | --: | --: | :-- |
| Temperature | −20 | 60 | °C |
| Humidity | 0 | 100 | % |
| Rain | 0 | 120 | mm/h |

## Payload

```json
{ "station": "backyard", "temperature": 23.4, "humidity": 61 }
```
