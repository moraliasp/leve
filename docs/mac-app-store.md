# Mac App Store

O código da variante está pronto (feature `mas`); por quê, em `docs/decisoes.md`, "Mac App Store: a mesma base, com sandbox". O que segue é do dono da conta Apple Developer da Moralia. Nada aqui passa pelo `release.yml`.

## Uma vez só

1. **Certificados** (portal Apple Developer, *Certificates*): **Apple Distribution** e **Mac Installer Distribution**. Pelo Xcode: *Settings › Accounts › Manage Certificates › +*. Conferir com `security find-identity -v`.
2. **App ID** `br.com.moralia.leve` (*Identifiers*), explícito, sem capability extra. O App Sandbox não é capability do portal.
3. **Perfil** (*Profiles › Distribution › Mac App Store Connect*) para esse App ID e o certificado Apple Distribution. Baixar o `.provisionprofile` e guardar fora do repositório.
4. **App no App Store Connect** (*Apps › + › New App*): macOS, nome, idioma principal, bundle ID `br.com.moralia.leve`, SKU. O nome "Leve" pode já estar em uso na loja; ter uma alternativa.
5. **Contratos** (*Business*): aceitar o que estiver pendente. App grátis não pede dados bancários.

## Cada versão

1. Provar no sandbox: `scripts/build-mas.sh --teste` gera um app com identificador próprio, que não toca nos dados do Leve instalado. Conferir: abrir `.md` com imagem ao lado (o app pede a pasta), reabrir e ver abas e Recentes, recarga ao salvar, link para outro `.md`, imprimir, exportar HTML, abrir no editor.
2. Gerar o pacote: `PERFIL=<caminho do .provisionprofile> scripts/build-mas.sh`. Sai um `.pkg` universal assinado, com número de build pela data (a loja recusa repetido).
3. Enviar o `.pkg` pelo **Transporter** e esperar o processamento no App Store Connect.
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
