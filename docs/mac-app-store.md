# Mac App Store

O código da variante está pronto (feature `mas`); por quê, em `docs/decisoes.md`, "Mac App Store: a mesma base, com sandbox". O que segue é do dono da conta Apple Developer da Moralia. Nada aqui passa pelo `release.yml`.

## Uma vez só

1. **Conta no Xcode** (*Settings › Accounts*) no time da Moralia, com um certificado **Apple Development** neste Mac. O `scripts/build-mas.sh` assina pelo Xcode com os certificados de distribuição gerenciados pela Apple (*Distribution Managed*, no portal) e cria ou renova sozinho o App ID e o perfil. Não é preciso criar Apple Distribution nem Mac Installer Distribution à mão.
2. **App no App Store Connect** (*Apps › + › New App*): macOS, nome, idioma principal, bundle ID `br.com.moralia.leve`, SKU. Feito em 31/12/2026: ficha **"Leve MD"** ("Leve" já estava em uso na loja), Apple ID 6854467731, SKU `leve-macos`, idioma principal pt-BR. O app instalado continua "Leve".
3. **Contratos** (*Business*): aceitar o que estiver pendente. App grátis não pede dados bancários.

## Cada versão

1. Provar no sandbox: `scripts/build-mas.sh --teste` gera um app com identificador próprio, que não toca nos dados do Leve instalado. Conferir: abrir `.md` com imagem ao lado (o app pede a pasta), reabrir e ver abas e Recentes, recarga ao salvar, link para outro `.md`, imprimir, exportar HTML, abrir no editor.
2. Gerar o pacote: `scripts/build-mas.sh`. Sai um `.pkg` universal assinado, com número de build pela data (a loja recusa repetido). Não envia nada.
3. Enviar ao App Store Connect: `scripts/build-mas.sh --enviar` (recompila e envia) ou o `.pkg` do passo 2 pelo **Transporter**. O build vai para o TestFlight, não para a revisão. O aviso "Upload Symbols Failed" (sem dSYM) não bloqueia.
4. Testar pelo **TestFlight** antes de mandar à revisão: é o único jeito de rodar o app com a assinatura da loja.
5. Preencher a ficha, escolher o build e *Submit for Review*.

## Ficha

| Campo | Valor |
| --- | --- |
| Categoria | Produtividade (já no pacote) |
| Criptografia | Só a do sistema; `ITSAppUsesNonExemptEncryption` = `false` no pacote |
| Privacidade | *Data Not Collected*; ver "Respostas dos questionários". Conferir com a área responsável antes de declarar |
| URL da política de privacidade | pt-BR: https://www.moralia.com.br/leve · inglês: https://www.moralia.com.br/leve-en (repo `moraliasp/moralia-site`; mudou o que o app guarda ou envia, mude lá também) |
| URL de suporte | https://github.com/moraliasp/leve/issues |
| Imagens | `design/loja/{pt-BR,en}/`; ver "Imagens" abaixo |
| Textos (pt-BR e inglês) | `design/loja/textos.md`; mudou lá, mude no App Store Connect |
| Países | 139 dos 175. Fora: os 27 da União Europeia (exigem declarar se a Moralia é "trader" pelo DSA; decidir com o jurídico antes de incluir), China continental (a Apple exige avaliação de segurança e declaração de IA generativa), Rússia, Belarus, Afeganistão, Iraque, Líbia, Mianmar, Venezuela e Iêmen (sanções ou conflito). País novo da loja não entra sozinho |
| Preço | Gratuito |
| Classificação etária | Tudo "não"; ver "Respostas dos questionários" |

A nota para a revisão também está em `design/loja/textos.md`.

## Respostas dos questionários

Declaradas no App Store Connect em 31/12/2026. Mudou o app, reveja aqui e lá.

**App Privacy** (*Do you or your third-party partners collect data from this app?*): **No**. Para a Apple, coletar é tirar o dado do aparelho e poder guardá-lo. O Leve não tem telemetria nem servidor; o que ele guarda fica no Mac. Imagem remota só carrega a pedido do leitor, direto do site dela, e a versão da loja não consulta atualização.

**Age Ratings** (sete etapas): resposta "não" ou "nenhum" em todas. Resultado calculado pela Apple: 4+ (Livre no Brasil).

| Pergunta | Resposta | Motivo |
| --- | --- | --- |
| Parental Controls, Age Assurance | Não | O app não tem esses recursos |
| Unrestricted Web Access | Não | Não há navegador; links abrem no navegador do sistema (`open_external`) |
| User-Generated Content, Social Media, Social Media Disabled for Users Under 13, Messaging and Chat | Não | Mostra arquivos do próprio leitor; nada é publicado nem trocado entre pessoas |
| Shared Location, Advertising | Não | Não existe no app |
| Temas adultos, saúde, sexualidade, violência, apostas | Nenhum | O app não traz conteúdo próprio além do documento de exemplo |

**Content Rights** (*contains, shows, or accesses third-party content?*): **No**. O app só abre os arquivos do leitor.

## Imagens

Prontas em `design/loja/pt-BR/` e `design/loja/en/`, PNG sem canal alfa (a loja recusa transparência).

| Arquivo | Medida | Onde sobe |
| --- | --- | --- |
| `captura-1` a `captura-8` | 2880×1800 | *App Previews and Screenshots* da versão, na ordem do número (até 10) |
| `header.png` | 3840×1646 | *Asset Library*, topo da página |
| `busca.png` | 3840×2560 | *Asset Library*, resultado de busca |
| `universal.png` | 5244×2950 | *Asset Library*, serve para os dois |

A Apple diz que header e busca aparecem no iOS 27 e no iPadOS 27 em diante; não há confirmação de que a Mac App Store os mostre. O que a loja do Mac usa com certeza são as capturas.

Na ficha: idioma novo precisa ser salvo antes de receber capturas. O ícone não tem campo de envio; vem do build e só aparece depois que ele é ligado à versão, cujo número tem de ser o mesmo do build.

Regerar: `pnpm exec vite --port 1428 --strictPort` num terminal e `PLAYWRIGHT_CORE=<pasta do playwright-core> node design/loja/gerar.mjs [idioma] [filtro]` em outro (precisa do WebKit do Playwright e do `ffmpeg`). As telas são o frontend do Leve com os documentos de exemplo ao lado; a moldura da janela é desenhada pelo script. Regras da loja para os textos: sem preço, URL, prêmio nem menção a outra plataforma.
