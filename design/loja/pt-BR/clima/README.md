# Estação do tempo

Uma estação meteorológica de quintal: três sensores, uma placa pequena e um painel que mostra o clima da última semana.

## Como funciona

```mermaid
flowchart LR
  S[Sensores] --> P[Placa]
  P --> F{Tem rede?}
  F -->|sim| B[(Banco)]
  F -->|não| C[Cartão SD]
  C --> B
  B --> D[Painel]
```

> [!TIP]
> Sem rede, as leituras ficam no cartão e sobem sozinhas quando a conexão volta.

## Próximos passos

- [x] Calibrar o sensor de umidade
- [x] Montar a caixa à prova d'água
- [ ] Trocar a bateria por um painel solar
- [ ] Publicar o [caderno de campo](caderno.md)

## Peças

| Peça | Função | Quantidade |
| :-- | :-- | --: |
| Sensor de temperatura | Ar e solo | 2 |
| Pluviômetro | Chuva acumulada | 1 |
| Placa | Leitura e envio | 1 |
