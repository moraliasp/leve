# Mac App Store

O código da variante está pronto (feature `mas`); por quê, em `docs/decisoes.md`, "Mac App Store: a mesma base, com sandbox". O que segue é do dono da conta Apple Developer da Moralia. Nada aqui passa pelo `release.yml`.

## Uma vez só

1. **Conta no Xcode** (*Settings › Accounts*) no time da Moralia, com um certificado **Apple Development** neste Mac. O `scripts/build-mas.sh` assina pelo Xcode com os certificados de distribuição gerenciados pela Apple (*Distribution Managed*, no portal) e cria ou renova sozinho o App ID e o perfil. Não é preciso criar Apple Distribution nem Mac Installer Distribution à mão.
2. **App no App Store Connect** (*Apps › + › New App*): macOS, nome, idioma principal, bundle ID `br.com.moralia.leve`, SKU. O nome "Leve" já está em uso na loja (recusado em 31/12/2026): o nome da ficha precisa ser outro; o app instalado continua "Leve".
3. **Contratos** (*Business*): aceitar o que estiver pendente. App grátis não pede dados bancários.

## Cada versão

1. Provar no sandbox: `scripts/build-mas.sh --teste` gera um app com identificador próprio, que não toca nos dados do Leve instalado. Conferir: abrir `.md` com imagem ao lado (o app pede a pasta), reabrir e ver abas e Recentes, recarga ao salvar, link para outro `.md`, imprimir, exportar HTML, abrir no editor.
2. Gerar o pacote: `scripts/build-mas.sh`. Sai um `.pkg` universal assinado, com número de build pela data (a loja recusa repetido). Não envia nada.
3. Enviar ao App Store Connect: `scripts/build-mas.sh --enviar` (recompila e envia) ou o `.pkg` do passo 2 pelo **Transporter**. O build vai para o TestFlight, não para a revisão.
4. Testar pelo **TestFlight** antes de mandar à revisão: é o único jeito de rodar o app com a assinatura da loja.
5. Preencher a ficha, escolher o build e *Submit for Review*.

## Ficha

| Campo | Valor |
| --- | --- |
| Categoria | Produtividade (já no pacote) |
| Criptografia | Só a do sistema; `ITSAppUsesNonExemptEncryption` = `false` no pacote |
| Privacidade | O app não coleta dados. Conferir com a área responsável antes de declarar |
| URL da política de privacidade | Obrigatória; **a definir** |
| URL de suporte | Obrigatória; sugestão: https://github.com/moraliasp/leve/issues |
| Capturas de tela | 1280×800, 1440×900, 2560×1600 ou 2880×1800; de 1 a 10 |
| Preço, países, classificação etária | **A definir** |

Nota sugerida para a revisão: o Leve é um visualizador de Markdown sem login. Para testar, abrir qualquer `.md`; se ele usar imagens da mesma pasta, o app pede acesso a ela.
