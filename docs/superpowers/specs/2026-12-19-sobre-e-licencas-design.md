# Abas Sobre e Licenças: design

Data: 2026-12-19. Estado: aprovado em 2026-12-19.

## Intenção

Terminar as configurações com duas abas: "Sobre", para qualquer pessoa, e "Licenças", só para quem se interessa por elas. Cumprir as licenças do que o Griska distribui antes da primeira versão pública.

## Comportamento

### Categorias

- A aba Privacidade sai. Os dois avisos dela vão para Sobre.
- Integrações continua em construção. A descrição vira "Conecte o Griska a outros aplicativos.", porque Notion e modelos de IA online usariam a internet.
- A ordem fica: Geral, Áudio, Gravação, Armazenamento, Integrações, Sobre, Licenças.

### Sobre

- **Cartão do app:** logo, "Griska" e a versão, lida do próprio app. Nas versões `0.x`, mostra também "Pré-lançamento".
- **Tudo fica neste computador:** gravações, transcrições e ditados não são enviados a ninguém. Não é preciso ter conta. A internet só é usada para baixar o modelo de transcrição e para verificar atualizações.
- **Grave apenas com autorização:** informe os participantes e obtenha o consentimento deles. As regras variam conforme o país.
- **Atualizações:** o botão "Verificar atualizações" consulta as releases publicadas no GitHub, incluindo as marcadas como pre-release.
  - Com versão nova: mostra o número e o botão "Abrir página de download".
  - Sem versão nova, ou sem nenhuma release publicada: diz que esta é a mais recente.
  - Sem conexão ou com erro: diz que não foi possível verificar.
  - Só consulta quando a pessoa clica. Não baixa nem instala nada.
- **Código-fonte:** um botão que abre o repositório no navegador.

### Licenças

- **No topo:** o Griska (GPL-3.0-or-later) e o modelo Parakeet TDT 0.6B v3, da NVIDIA (CC-BY-4.0).
- **Abaixo, com busca por nome:** todas as bibliotecas distribuídas, com versão e licença. Inclui as de Rust, as da interface, a fonte Geist e o ONNX Runtime.
- **Ao clicar em um item:** abre o texto da licença, com os avisos de copyright. Os textos ficam no idioma original.
- A lista só é carregada ao abrir a aba.

## Licença do Griska

- O texto oficial da GPL-3.0 vai em `LICENSE`, na raiz. O `package.json`, o `Cargo.toml`, os pacotes de instalação e o README passam a indicar `GPL-3.0-or-later`.
- As licenças das bibliotecas de Rust foram conferidas e são compatíveis com a GPL-3.0: permissivas ou MPL-2.0.

## Como a lista é gerada

- Um script em Node lê as dependências de Rust e da interface e grava um arquivo no repositório. Dependências só de teste ou de compilação ficam de fora. Windows e Linux entram na mesma lista.
- Textos iguais são guardados uma vez só.
- O script para com erro se uma biblioteca não tiver licença conhecida. Alguns pacotes não trazem o texto: para eles, o script usa uma lista pequena de textos adicionados à mão.
- O ONNX Runtime não aparece nas dependências, porque é baixado já compilado. Ele entra à mão, com os avisos de terceiros dele.
- O AppImage leva também bibliotecas do sistema, como o WebKitGTK (LGPL). Elas entram à mão.
- O arquivo guarda um resumo dos dois arquivos de lock, sem contar a versão do Griska. Um teste do `pnpm test` falha se eles mudarem sem a lista ser gerada de novo. Não precisa de internet nem de mudanças no CI.

## O que seria um fracasso

- Uma biblioteca nova ficar de fora sem ninguém perceber.
- O app acessar a internet sem um clique, além do modelo.
- O aviso de privacidade afirmar algo que o app não cumpre.

## Abordagens

| | Como funciona | Troca |
|---|---|---|
| A | Lista curta em Sobre, só com nomes | rápida, mas não cumpre as licenças |
| B | Lista curta em Sobre e um arquivo de texto com tudo | cumpre, mas tira a pessoa do app |
| C | Aba própria, com a lista completa e os textos | mais uma aba, e o arquivo precisa ser gerado quando as dependências mudam |

**Decisão do usuário:** C, com a licença do Griska junto. Para o Griska, GPL-3.0 em vez de MIT.

## Decisões minhas, a conferir

- `GPL-3.0-or-later` em vez de `only`: permite adotar uma versão futura da GPL sem pedir autorização a cada colaborador.
- A consulta de atualizações é feita no Rust, com o `ureq` que o app já usa. A interface continua sem acesso à internet.
- Os links abrem por comandos do Rust com endereços fixos. A interface não pode abrir um endereço qualquer.

## Fora do escopo

- Instalar atualizações pelo app ou avisar sobre elas sem a pessoa pedir.
- Cabeçalho de licença em cada arquivo do código.
