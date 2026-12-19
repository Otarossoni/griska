# Configurações de áudio: design

Data: 2026-12-18. Estado: aprovado em 2026-12-18.

## Intenção

Deixar a pessoa escolher, uma vez só, o que o Griska captura, e conferir antes da reunião se os dispositivos funcionam.

## Comportamento

- **Padrão do Griska:** o microfone e a saída escolhidos nas configurações são salvos e viram o padrão do app. "Padrão do sistema" continua sendo uma opção.
- **Barra lateral e início:** mostram o padrão do Griska com a etiqueta "Padrão". Escolher outro dispositivo ali vale até fechar o app. Mudar o padrão nas configurações passa a valer na hora e desfaz essa troca.
- **Dispositivo desconectado:** o app usa o padrão do sistema e volta ao escolhido quando ele reaparece.
- **Capturar áudio do sistema:** desligado, só o microfone é gravado. A barra lateral e o início mostram a fonte como desligada. Sem microfone, não dá para gravar.
- **Teste dos dispositivos:** fica em um cartão separado, embaixo das opções, porque não altera nada. Mostra o nível de cada fonte em uma barra e em dB.
  - Usa os dispositivos escolhidos em cima e acompanha as trocas.
  - Termina no botão, ao sair da aba, ao esconder a janela e quando uma gravação ou um ditado começa.
  - Fica bloqueado durante uma gravação ou um ditado.
- **Durante uma gravação:** os dispositivos e a chave ficam bloqueados. Durante um ditado, o microfone também, como já era na barra lateral.

## O que seria um fracasso

- Abrir o microfone sem a pessoa pedir.
- Salvar o áudio do teste.
- O teste atrapalhar uma gravação ou um ditado.

## Abordagens

| | Como funciona | Troca |
|---|---|---|
| A | As barras só funcionam durante o teste | exige um clique, mas o microfone só abre a pedido |
| B | As barras funcionam ao entrar na aba, como no protótipo | resposta imediata, mas o sistema avisa que o microfone está em uso só por abrir a aba |

**Decisão do usuário:** A, com o teste em um cartão próprio.

Os níveis são medidos no Rust, com a mesma captura da gravação. A webview não oferece uma captura confiável do som do computador.
