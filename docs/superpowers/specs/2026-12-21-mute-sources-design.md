# Ligar e desligar uma fonte durante a gravação

## Intenção

Hoje, para não gravar uma conversa paralela, é preciso pausar tudo e perder o que os outros dizem. Cada fonte passa a ter o próprio botão. Desligada, a faixa dela segue em silêncio, no mesmo tempo da outra.

## Objetivos

- Um botão para o microfone e outro para o áudio do sistema, em quatro lugares:
  - Início, na linha de cada dispositivo;
  - barra de gravação das outras telas;
  - pílula, entre os botões que aparecem com o mouse em cima;
  - menu da bandeja, com um item por fonte.
- Na bandeja, os itens das fontes e "Pausar gravação" só aparecem durante uma gravação. No ditado, aparece "Pausar ditado", sem os das fontes. Uma fonte fora da gravação ou desconectada não tem item.
- Fonte desligada: ícone riscado, texto "Desligado" e onda parada. Na pílula, o ícone riscado aparece mesmo sem o mouse em cima.
- Nada do que foi ouvido com a fonte desligada vai para o disco.
- Religar é imediato e não falha.

## Regras

- Só valem para as fontes que entraram na gravação e não foram desconectadas.
- Dá para desligar as duas e para mudar durante a pausa.
- Cada gravação começa com as fontes ligadas.
- O aviso de microfone mudo não aparece no fim se o microfone foi desligado em algum momento.

## Fora do escopo

- Atalhos globais.
- Incluir na gravação uma fonte que ficou de fora no início.
- Marcar na gravação salva os trechos desligados.

## Abordagens

1. **Trocar o áudio por zeros ao gravar.** Escolhida. O dispositivo continua aberto, como na pausa. O sistema continua mostrando o microfone em uso.
2. Fechar e reabrir o dispositivo. O indicador do sistema apaga, mas religar demora e pode falhar.
3. Gravar tudo e cortar no fim. A conversa paralela iria para o disco.

## Limites

- Desligar o microfone no Griska não o desliga no Meet ou no Zoom.
- Com caixas de som, o microfone ainda capta o som do computador, mesmo com o áudio do sistema desligado.

## Decisões minhas, a conferir

- O ícone da bandeja não muda quando uma fonte está desligada.
- Ao religar, os primeiros 50 ms são descartados, como ao retomar de uma pausa: o som chega ao app um pouco depois.
- Se o microfone está desligado ou desconectado, as barras da pílula mostram o áudio do sistema.
