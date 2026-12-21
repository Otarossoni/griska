# Pendências

Ideias e melhorias para depois. Para adicionar uma, copie o modelo no fim do arquivo. Quando ficar pronta, marque com `[x]`.

## Integração com o sistema operacional

- [x] Continuar na bandeja do sistema ao fechar a janela
- [x] Iniciar e parar a gravação pelo menu da bandeja
- [x] Pausar e retomar a gravação pelo menu da bandeja
- [x] Iniciar, pausar e finalizar o ditado pelo menu da bandeja
- [x] Abrir as Configurações pelo menu da bandeja
- [x] Inicializar junto ao sistema, escondido na bandeja
- [ ] **Testar a inicialização junto ao sistema no Windows**
  - O quê: ligar a opção, reiniciar o computador e conferir que o app abre só na bandeja.
  - Por quê: desligar pelo Windows já funcionou. O comando de inicialização só foi executado à mão, sem reiniciar.
- [x] Mostrar a gravação ou o ditado em uma pílula no canto da tela, com a janela fora de vista
- [x] Gravar e ditar pela pílula, que pode ficar sempre na tela, e abrir a gravação ao terminar pela pílula ou pela bandeja
- [x] Declarar a `gtk-layer-shell`, usada pela pílula, nos pacotes do Linux
- [x] **Corrigir a janela vazia em placas NVIDIA**
  - O quê: desenhar a janela inteira no X11 com o driver da NVIDIA, no AppImage e nos outros pacotes.
  - Por quê: nesse modo, o WebKitGTK 2.54 não desenhava a janela (`Failed to create GBM buffer`). O AppImage, com o 2.52 do Ubuntu 24.04, já abria bem em uma RTX 5070, mas as atualizações do Ubuntu podem trazer a versão com o problema.
- [ ] **Testar a pílula no Windows**
  - O quê: conferir que os cliques em volta dela chegam ao programa de trás, também quando ela aparece, e que ela abre, fecha e muda de tamanho sem cortes nas oito posições. Testar também com dois monitores e com a escala da tela em 125% ou 150%.
  - Por quê: os botões, os modos e as posições funcionaram. Ela pegava os cliques em uma faixa de 20 px em volta, e a correção, que também tirou a sombra dela no Windows, ainda não foi testada lá.
- [ ] **Testar os atalhos globais no Windows e no GNOME**
  - O quê: no Windows, escolher uma tecla já usada por outro programa e conferir que um aviso aparece ao soltar as teclas. No GNOME, ligar a opção, trocar as teclas, gravar, pausar e ditar a partir de outro programa, reabrir o app, recusar a confirmação e conferir que as teclas anteriores continuam.
  - Por quê: no Windows, o resto funcionou, mas faltava esse aviso, e a correção ainda não foi testada lá. No GNOME, as teclas são pedidas de outra forma.
- [x] Mostrar no ícone da bandeja se o app está gravando, pausado ou ditando
- [x] **Notificar ao iniciar e finalizar uma gravação**
  - O quê: enviar uma notificação do sistema operacional a cada mudança, com uma opção em Configurações para desligar.
  - Por quê: confirma o que aconteceu quando a gravação é controlada pela bandeja, com a janela escondida.
- [ ] **Testar a bandeja no Windows**
  - O quê: pelo menu, ditar, abrir as configurações e sair, também durante uma gravação. Conferir o ícone em uma barra de tarefas clara.
  - Por quê: gravar, pausar, fechar e reabrir a janela funcionaram. O ícone, quase branco, ganhou um contorno escuro, que ainda não foi visto no Windows.
- [x] **Notificar quando a gravação parar por falta de espaço**
  - O quê: enviar uma notificação do sistema operacional quando o app parar e salvar a gravação porque o disco está quase cheio.
  - Por quê: durante a reunião, a janela do Griska costuma estar escondida. O aviso dentro do app pode passar despercebido.
- [ ] **Testar as notificações no Windows, no macOS e no GNOME**
  - O quê: no Windows, clicar na de início e desconectar todos os dispositivos durante uma gravação, com outro programa na frente. Conferir que não há mais uma linha vazia no texto. No macOS e no GNOME, com a janela fechada para a bandeja e a pílula desligada, iniciar e parar uma gravação, desconectar os dispositivos e clicar em cada notificação. No GNOME, também minimizar a janela pelo sistema.
  - Por quê: no Windows, as de início e fim apareceram, e clicar na de gravação salva funcionou. O GNOME não mostra a pílula, e lá o app não percebe quando é o sistema que minimiza a janela: as de início e fim podem faltar.

## Gravação

- [ ] **Testar a gravação em um computador com Windows**
  - O quê: desconectar o microfone e a saída de áudio durante uma gravação.
  - Por quê: o resto funcionou, incluindo a recuperação depois de encerrar o app à força.
- [x] Escolher os dispositivos e testá-los em Configurações
- [x] Testar as configurações de áudio no Windows
- [x] Pausar e retomar
- [x] Dar nome à gravação enquanto ela acontece
- [x] Descartar a gravação em andamento
- [x] **Exportar gravações**
  - O quê: copiar todas as gravações, ou só as selecionadas, para uma pasta escolhida pela pessoa. Cada gravação vira uma pasta com nome legível, com o áudio e a transcrição em TXT.
  - Por quê: substitui a escolha da pasta onde as gravações são salvas. Trocar de pasta exigiria mover a biblioteca inteira, com risco de falhar no meio ou de ela sumir com um disco desconectado.
- [x] **Fazer e importar backup das gravações**
  - O quê: copiar as gravações completas para uma pasta e trazê-las para o Griska de outro computador, sem substituir as que já estão lá. Configurações e histórico do ditado ficam de fora.
  - Por quê: a exportação em TXT é para usar fora do app e não pode ser importada.
- [ ] **Testar a exportação e o backup no Windows**
  - O quê: fazer backup em um pendrive e importar em outro computador.
  - Por quê: exportar, fazer backup e importar funcionaram, mas só em uma pasta do mesmo computador.
- [x] **Abrir a pasta das gravações em Configurações**
  - O quê: um botão que abre a pasta no gerenciador de arquivos. Antes de abrir, um aviso explica que copiar é seguro, mas que mover, renomear, editar ou apagar arquivos ali pode corromper as gravações. O mesmo aviso aparece ao abrir a pasta de uma gravação.
  - Por quê: dá acesso aos arquivos originais sem que a pessoa estrague a biblioteca por engano.
- [x] Atalhos globais de teclado para iniciar e parar
- [ ] **Ligar e desligar o microfone ou o som do computador durante a gravação**
  - O quê: um botão para cada fonte. Desligada, a faixa dela segue em silêncio.
  - Por quê: hoje, para não gravar uma conversa paralela, é preciso pausar tudo e perder o que os outros dizem.
- [ ] **Reconectar um dispositivo durante a gravação**
  - O quê: voltar a gravar um dispositivo que foi desconectado e reapareceu.
  - Por quê: hoje, a faixa dele segue em silêncio até o fim.
- [x] **Mostrar o formato e o tamanho estimado durante a gravação**
  - O quê: exibir, no banner do Início, o formato e o espaço ocupado até o momento.
  - Por quê: ajuda a decidir se há disco para uma reunião longa.
- [x] **Abrir a gravação ao parar**
  - O quê: ir para a tela da gravação e avisar que ela foi salva.
  - Por quê: antes, o app continuava no Início, sem confirmar que deu certo.

## Biblioteca

Do protótipo, ainda não feitas.

- [x] Menu de ações em cada gravação, no card e na lista
- [x] **Tocar direto do card ou da lista**
  - O quê: um botão de tocar e pausar em cada gravação, sem sair da tela.
  - Por quê: facilita achar a gravação certa.
- [x] Atalhos de teclado: F2 para renomear e Del para excluir
- [x] **Mostrar quanto do disco as gravações ocupam**
  - O quê: separar as gravações dos outros arquivos no indicador da barra lateral. Clicar nele abre Configurações › Armazenamento.
  - Por quê: antes, só aparecia o total usado e livre.

## Sobre e licenças

- [x] Aba Sobre, com a versão, os avisos de privacidade e a verificação de atualizações
- [x] Aba Licenças, com a do Griska, a do modelo e as de todas as bibliotecas
- [ ] **Testar a verificação de atualizações com uma versão publicada**
  - O quê: em um app com versão anterior, verificar, abrir a página de download e conferir no Windows e no Linux.
  - Por quê: ainda não há nenhuma release, e a resposta com uma versão nova só foi testada com dados de exemplo.

## Instalação

- [ ] **Wizard de instalação**
  - O quê: instalar o app no Linux e no Windows já com tudo o que ele precisa, incluindo o modelo de transcrição.
  - Por quê: o app é distribuído como executável, e a pessoa não deve precisar instalar nem baixar nada depois.
- [x] **Compilar a versão distribuída em um Linux mais antigo**
  - O quê: gerar o executável em um sistema com uma versão antiga da glibc. A release é compilada no Ubuntu 24.04, com a glibc 2.39.
  - Por quê: compilado no computador de desenvolvimento, ele exige glibc 2.43 e não abre em distribuições mais antigas.
  - Limite: não abre no Ubuntu 22.04 nem no Debian 12. O ONNX Runtime pronto exige glibc 2.38, e ir além pediria compilá-lo do zero.

## Transcrição

- [x] Transcrever no próprio computador, com o Parakeet TDT 0.6B v3
- [ ] **Testar a transcrição em um notebook básico e com caixas de som**
  - O quê: transcrever em um notebook básico e medir o tempo e a memória. Conferir também, com caixas de som, que as falas dos outros não aparecem como "Você".
  - Por quê: no Windows, em um computador potente, 1h05 de áudio sintético levou cerca de 5 minutos, com pico de 1 GB no processo do app.
- [x] Clicar numa fala da transcrição leva o áudio àquele ponto
- [x] Exportar a transcrição em Markdown ou texto, pelo menu Exportar da aba Transcrição
- [x] Buscar na transcrição com Ctrl+F
- [ ] Diferenciar os participantes remotos entre si (sem previsão)

## Ditado

- [x] Ditar na tela "Ditado", com o texto chegando a cada pausa da fala
- [x] Conferir a qualidade com termos técnicos em inglês
- [x] Histórico com os 15 últimos ditados e até 10 fixados
- [x] Atalho global para iniciar e finalizar
- [x] Testar o ditado em Windows

## Integrações

Sem previsão. Até lá, a aba em Configurações fica em construção.

- [ ] **Enviar transcrições para o Obsidian**
  - O quê: salvar a transcrição como nota em Markdown na pasta do vault escolhida pela pessoa.
  - Por quê: quem organiza as reuniões em notas não precisa copiar o texto à mão.
- [ ] **Enviar transcrições para o Notion**
  - O quê: criar uma página com a transcrição na conta da pessoa.
  - Por quê: o mesmo do Obsidian, para quem usa o Notion. Exige conta e internet.
- [ ] **Resumir transcrições com modelos de IA**
  - O quê: gerar um resumo da reunião a partir da transcrição.
  - Por quê: ler a transcrição inteira demora. Se o modelo for online, o texto sai do computador, e a pessoa precisa saber disso antes.

## Modelo

```
- [ ] **Título curto**
  - O quê: o que deve acontecer.
  - Por quê: que problema resolve.
```
