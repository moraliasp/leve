# Weather station

A backyard weather station: three sensors, one small board and a dashboard with the past week at a glance.

## How it works

```mermaid
flowchart LR
  S[Sensors] --> P[Board]
  P --> F{Online?}
  F -->|yes| B[(Database)]
  F -->|no| C[SD card]
  C --> B
  B --> D[Dashboard]
```

> [!TIP]
> When offline, readings stay on the card and sync by themselves once the connection is back.

## Next steps

- [x] Calibrate the humidity sensor
- [x] Build the waterproof case
- [ ] Swap the battery for a solar panel
- [ ] Publish the [field journal](journal.md)

## Parts

| Part | Role | Quantity |
| :-- | :-- | --: |
| Temperature sensor | Air and soil | 2 |
| Rain gauge | Total rainfall | 1 |
| Board | Reads and sends | 1 |
