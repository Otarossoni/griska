# Pendências

Ideias e melhorias para depois. Para adicionar uma, copie o modelo no fim do arquivo. Quando ficar pronta, marque com `[x]`.

## Integração com o sistema operacional

- [x] Continuar na bandeja do sistema ao fechar a janela
- [x] Iniciar e parar a gravação pelo menu da bandeja
- [x] Pausar e retomar a gravação pelo menu da bandeja
- [x] Iniciar, pausar e finalizar o ditado pelo menu da bandeja
- [x] Inicializar junto ao sistema, escondido na bandeja
- [ ] **Testar a inicialização junto ao sistema no Windows**
  - O quê: ligar a opção, reiniciar e conferir que o app abre só na bandeja. Desligar pelo Gerenciador de Tarefas e conferir que a opção aparece desligada.
  - Por quê: só foi testada no Linux, com o KDE.
- [x] Mostrar a gravação ou o ditado em uma pílula no canto da tela, com a janela fora de vista
- [x] Gravar e ditar pela pílula, que pode ficar sempre na tela, e abrir a gravação ao terminar pela pílula ou pela bandeja
- [x] Declarar a `gtk-layer-shell`, usada pela pílula, nos pacotes do Linux
- [ ] **Corrigir o AppImage em placas NVIDIA**
  - O quê: abrir o AppImage em um computador com NVIDIA e corrigir a janela, que pode aparecer vazia ou incompleta.
  - Por quê: o AppImage roda em X11. Nesse modo, com uma RTX 5070 em uma tela virtual, o WebKit não desenhou a janela (`Failed to create GBM buffer`). Com `WEBKIT_DISABLE_DMABUF_RENDERER=1`, desenhou só partes dela. Com o driver Mesa, funcionou.
- [ ] **Testar a pílula no Windows**
  - O quê: minimizar e fechar para a bandeja durante uma gravação, usar os botões, trocar a posição e, no modo "Sempre", gravar e ditar com a janela fechada. Conferir que os cliques ao redor chegam ao programa de trás, também no primeiro segundo depois que ela aparece.
  - Por quê: só foi testada no Linux, com o KDE.
- [ ] **Testar os atalhos globais no Windows e no GNOME**
  - O quê: ligar a opção, trocar as teclas, gravar, pausar e ditar a partir de outro programa e reabrir o app. No GNOME, também recusar a confirmação e conferir que as teclas anteriores continuam. No Windows, escolher uma tecla já usada por outro programa.
  - Por quê: só foram testados no KDE com Wayland, e em parte no X11. No GNOME, as teclas são pedidas de outra forma.
- [ ] **Escolher um atalho que já é de outro programa**
  - O quê: ao pressionar a combinação no campo, avisar quem a usa. Uma saída a testar é bloquear os atalhos do sistema só durante a escolha.
  - Por quê: hoje, no KDE, o outro programa reage à tecla e o campo continua esperando.
- [ ] **Arrastar a pílula para mudar a posição**
  - O quê: ao soltar, encaixar na mais próxima das oito posições.
  - Por quê: hoje, é preciso abrir as Configurações.
- [x] Mostrar no ícone da bandeja se o app está gravando, pausado ou ditando
- [ ] **Notificar ao iniciar e finalizar uma gravação**
  - O quê: enviar uma notificação do sistema operacional a cada mudança, com uma opção em Configurações para desligar.
  - Por quê: confirma o que aconteceu quando a gravação é controlada pela bandeja, com a janela escondida.
- [ ] **Testar a bandeja no Windows**
  - O quê: fechar a janela, reabrir pelo ícone, pausar e retomar uma gravação e sair pelo menu. Conferir também o ícone em uma barra de tarefas clara.
  - Por quê: só foi testada no Linux, com o KDE. O ícone é quase branco e pode sumir em um fundo claro.
- [ ] **Notificar quando a gravação parar por falta de espaço**
  - O quê: enviar uma notificação do sistema operacional quando o app parar e salvar a gravação porque o disco está quase cheio.
  - Por quê: durante a reunião, a janela do Griska costuma estar escondida. O aviso dentro do app pode passar despercebido.

## Gravação

- [ ] **Testar a gravação em um computador com Windows**
  - O quê: gravar, pausar, retomar, dar nome, descartar, ouvir, desconectar um dispositivo e fechar o app durante uma gravação.
  - Por quê: o suporte foi programado, mas só o Linux foi testado.
- [x] Escolher os dispositivos e testá-los em Configurações
- [ ] **Testar as configurações de áudio no Windows**
  - O quê: escolher dispositivos, reabrir o app e conferir que a escolha continua. Iniciar o teste e conferir as duas barras.
  - Por quê: a captura do som do computador tem código próprio do Windows.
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
  - O quê: exportar, fazer backup em um pendrive e importar em outro computador.
  - Por quê: só os testes automáticos foram feitos, no Linux.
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
- [ ] **Mostrar o formato e o tamanho estimado durante a gravação**
  - O quê: exibir, no banner do Início, o formato e o espaço ocupado até o momento.
  - Por quê: ajuda a decidir se há disco para uma reunião longa.
- [ ] **Abrir a gravação ao parar**
  - O quê: ir para a tela da gravação e avisar que ela foi salva.
  - Por quê: hoje, o app continua no Início, sem confirmar que deu certo.

## Biblioteca

Do protótipo, ainda não feitas.

- [ ] **Menu de ações em cada gravação**
  - O quê: um botão "⋯" no card e na lista, com renomear, exportar, abrir a pasta e excluir.
  - Por quê: hoje, é preciso abrir a gravação ou selecioná-la.
- [ ] **Tocar direto do card ou da lista**
  - O quê: um botão de tocar e pausar em cada gravação, sem sair da tela.
  - Por quê: facilita achar a gravação certa.
- [ ] **Exportar pela tela da gravação, com escolha de formato**
  - O quê: um botão "Exportar" com WAV, FLAC, MP3 e Opus. MP3 e Opus precisam de bibliotecas com licença compatível.
  - Por quê: hoje, só dá para exportar pela seleção ou em Configurações, no formato gravado.
- [ ] Atalhos de teclado: F2 para renomear e Del para excluir
- [ ] **Mostrar quanto do disco as gravações ocupam**
  - O quê: separar as gravações dos outros arquivos no indicador da barra lateral. Clicar nele abre Configurações › Armazenamento.
  - Por quê: hoje, só aparece o total usado e livre.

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
- [ ] **Compilar a versão distribuída em um Linux mais antigo**
  - O quê: gerar o executável em um sistema com uma versão antiga da glibc.
  - Por quê: compilado no computador de desenvolvimento, ele exige glibc 2.43 e não abre em distribuições mais antigas.

## Transcrição

- [x] Transcrever no próprio computador, com o Parakeet TDT 0.6B v3
- [ ] **Testar a transcrição em Windows, em um notebook básico e com uma reunião longa**
  - O quê: baixar o modelo, transcrever nos modos manual e automático, e medir o tempo e a memória.
  - Por quê: só foi testada em um computador potente com Linux, com até 10 minutos de áudio repetido. O uso de memória chega a cerca de 2 GB.
- [x] Clicar numa fala da transcrição leva o áudio àquele ponto
- [ ] Exportar também para Markdown e SRT
- [ ] Opção em Configurações: manter a gravação na íntegra ou somente a transcrição
  - O padrão é manter a gravação. O áudio só é apagado depois que a transcrição for salva sem erro.
- [ ] Diferenciar os participantes remotos entre si (sem previsão)

## Ditado

- [x] Ditar na tela "Ditado", com o texto chegando a cada pausa da fala
- [x] Conferir a qualidade com termos técnicos em inglês
- [x] Histórico com os 15 últimos ditados e até 10 fixados
- [ ] **Corrigir nomes que o modelo não conhece**
  - O quê: uma lista de correções feita pela pessoa, como "Grisca" para "Griska".
  - Por quê: nomes próprios quase sempre saem errados.
- [x] Atalho global para iniciar e finalizar
- [ ] Exportar o ditado em TXT ou Markdown
- [ ] Testar o ditado em Windows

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
