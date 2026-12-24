# Pendências

Ideias e melhorias para depois. Para adicionar uma, copie o modelo no fim do arquivo. Quando ficar pronta, marque com `[x]`.

## Integração com o sistema operacional

- [x] Continuar na bandeja do sistema ao fechar a janela
- [x] Iniciar e parar a gravação pelo menu da bandeja
- [x] Pausar e retomar a gravação pelo menu da bandeja
- [x] Iniciar, pausar e finalizar o ditado pelo menu da bandeja
- [x] Abrir as Configurações pelo menu da bandeja
- [x] Inicializar junto ao sistema, escondido na bandeja
- [x] Testar a inicialização junto ao sistema no Windows
- [x] Mostrar a gravação ou o ditado em uma pílula no canto da tela, com a janela fora de vista
- [x] Gravar e ditar pela pílula, que pode ficar sempre na tela, e abrir a gravação ao terminar pela pílula ou pela bandeja
- [x] Declarar a `gtk-layer-shell`, usada pela pílula, nos pacotes do Linux
- [x] **Corrigir a janela vazia em placas NVIDIA**
  - O quê: desenhar a janela inteira no X11 com o driver da NVIDIA, no AppImage e nos outros pacotes.
  - Por quê: nesse modo, o WebKitGTK 2.54 não desenhava a janela (`Failed to create GBM buffer`). O AppImage, com o 2.52 do Ubuntu 24.04, já abria bem em uma RTX 5070, mas as atualizações do Ubuntu podem trazer a versão com o problema.
- [x] Testar a pílula no Windows
- [ ] **Testar a pílula no Windows com dois monitores**
  - O quê: movê-la de um monitor para o outro, e abrir e fechar com o mouse em cada um.
  - Por quê: só foi testada com um.
- [x] Testar os atalhos globais no Windows
- [ ] **Testar os atalhos globais no GNOME**
  - O quê: ligar a opção, trocar as teclas, gravar, pausar e ditar a partir de outro programa, reabrir o app, recusar a confirmação e conferir que as teclas anteriores continuam.
  - Por quê: no GNOME, as teclas são pedidas de outra forma.
- [x] Mostrar no ícone da bandeja se o app está gravando, pausado ou ditando
- [x] **Notificar ao iniciar e finalizar uma gravação**
  - O quê: enviar uma notificação do sistema operacional a cada mudança, com uma opção em Configurações para desligar.
  - Por quê: confirma o que aconteceu quando a gravação é controlada pela bandeja, com a janela escondida.
- [x] Testar a bandeja no Windows
- [x] **Notificar quando a gravação parar por falta de espaço**
  - O quê: enviar uma notificação do sistema operacional quando o app parar e salvar a gravação porque o disco está quase cheio.
  - Por quê: durante a reunião, a janela do Griska costuma estar escondida. O aviso dentro do app pode passar despercebido.
- [x] Testar as notificações no Windows
- [ ] **Testar as notificações no macOS e no GNOME**
  - O quê: com a janela fechada para a bandeja e a pílula desligada, iniciar e parar uma gravação, desconectar os dispositivos e clicar em cada notificação. No GNOME, também minimizar a janela pelo sistema.
  - Por quê: o GNOME não mostra a pílula, e lá o app não percebe quando é o sistema que minimiza a janela: as de início e fim podem faltar.

## Gravação

- [x] Testar a gravação em um computador com Windows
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
- [x] **Ligar e desligar o microfone ou o som do computador durante a gravação**
  - O quê: um botão para cada fonte, no Início, na barra de gravação, na pílula e na bandeja. Desligada, a faixa dela segue em silêncio.
  - Por quê: antes, para não gravar uma conversa paralela, era preciso pausar tudo e perder o que os outros diziam.
- [x] **Testar os botões de ligar e desligar cada fonte no Windows**
  - O quê: desligar e ligar cada fonte pela pílula, deitada e em pé, e pela bandeja. Conferir que os itens da bandeja aparecem e somem com a gravação.
  - Por quê: a pílula e o menu da bandeja funcionam de outra forma no Windows.
- [x] **Reconectar um dispositivo durante a gravação**
  - O quê: voltar a gravar um dispositivo que foi desconectado e reapareceu. Se todos caírem, a gravação espera 1 minuto antes de parar.
  - Por quê: antes, a faixa dele seguia em silêncio até o fim.
- [x] Testar a reconexão do microfone no Windows
- [ ] **Testar a reconexão da saída no Windows e com Bluetooth**
  - O quê: durante a gravação, desconectar e reconectar a saída, e um aparelho Bluetooth, e conferir que as faixas voltam. Repetir sem reconectar nada, e conferir que a gravação para depois de 1 minuto.
  - Por quê: o áudio funciona de outra forma no Windows. Um aparelho Bluetooth pode voltar com outro identificador, e aí não é reconhecido.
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
- [x] Testar a verificação de atualizações no Windows, com uma versão publicada
- [ ] **Testar a verificação de atualizações no Linux e no macOS**
  - O quê: em um app com versão anterior, verificar e abrir a página de download.
  - Por quê: com uma versão publicada, só foi testada no Windows.

## Instalação

- [x] **Onboarding na primeira abertura**
  - O quê: em uma janela pequena, com três passos: o download do modelo de transcrição, sem esperar por ele; a escolha e o teste do microfone e da saída; e a conclusão.
  - Por quê: substitui o wizard de instalação. É a mesma tela em todos os sistemas, e o instalador continua pequeno, sem baixar o modelo de novo a cada versão.
- [x] Testar o onboarding no Windows
- [ ] **Testar o onboarding no macOS**
  - O quê: em uma instalação nova, passar pelos três passos, com e sem internet, e conferir o pedido de permissão do microfone e que a janela cresce no fim.
  - Por quê: a versão 0.0.2 funcionou em um Mac, mas esses passos não foram conferidos um a um.
- [x] **Compilar a versão distribuída em um Linux mais antigo**
  - O quê: gerar o executável em um sistema com uma versão antiga da glibc. A release é compilada no Ubuntu 24.04, com a glibc 2.39.
  - Por quê: compilado no computador de desenvolvimento, ele exige glibc 2.43 e não abre em distribuições mais antigas.
  - Limite: não abre no Ubuntu 22.04 nem no Debian 12. O ONNX Runtime pronto exige glibc 2.38, e ir além pediria compilá-lo do zero.

## Transcrição

- [x] Transcrever no próprio computador, com o Parakeet TDT 0.6B v3
- [x] Conferir, com caixas de som, que as falas dos outros não aparecem como "Você"
- [ ] **Testar a transcrição em um notebook básico**
  - O quê: transcrever em um notebook básico e medir o tempo e a memória.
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

- [x] **Enviar transcrições para o Obsidian**
  - O quê: salvar a transcrição como nota em Markdown, em uma pasta dentro do vault escolhido pela pessoa. A nota é criada quando a transcrição termina, ou pelo botão na tela da gravação.
  - Por quê: quem organiza as reuniões em notas não precisa copiar o texto à mão.
- [x] Testar a integração com o Obsidian no Windows
- [ ] **Testar a integração com o Obsidian no macOS**
  - O quê: conectar um vault detectado e um escolhido à mão, transcrever, gerar um resumo, abrir as duas notas pelos botões e reenviar. Conferir se o link do resumo abre a transcrição. No Linux, repetir com o Obsidian do Flatpak e do Snap.
  - Por quê: a lista de vaults fica em outra pasta em cada sistema, e o link que abre a nota depende de como o Obsidian foi instalado.
- [x] **Resumir transcrições com modelos de IA**
  - O quê: gerar um resumo da gravação a partir da transcrição, com a conta da pessoa na OpenAI e o modelo que ela escolher.
  - Por quê: ler a transcrição inteira demora. O texto sai do computador, e o app avisa disso antes de conectar.
- [x] Testar os resumos no Windows
- [ ] **Testar os resumos no macOS**
  - O quê: conectar, gerar um resumo, fechar e abrir o app, gerar outro e desconectar.
  - Por quê: a chave fica no cofre de senhas do sistema, que é diferente em cada um.
- [x] **Enviar o resumo ao Obsidian**
  - O quê: o resumo vira uma nota própria, com link para a da transcrição. Cada um pode ser enviado sozinho, à mão ou automaticamente.
  - Por quê: o resumo é o que mais se consulta depois, e juntar os dois mexeria em uma nota que a pessoa pode ter editado.
- [x] **Guardar a chave de cada provedor de IA**
  - O quê: trocar de provedor sem apagar a chave do anterior. A janela de conexão oferece a chave salva e o último modelo usado ali.
  - Por quê: comparar provedores exigia colar a chave de novo a cada troca.
- [ ] **Testar o Claude com uma chave real**
  - O quê: trocar da OpenAI para o Claude e voltar, com as duas chaves. Se der, usar também uma conta sem crédito. Conectar e gerar resumos já foram testados.
  - Por quê: os testes automáticos usam respostas de exemplo, e a documentação da Anthropic não diz o código do erro de falta de crédito.
- [ ] **Testar a DeepSeek com uma chave real**
  - O quê: trocar para outro provedor e voltar, com as duas chaves. Se der, usar também uma conta sem saldo. Conectar e gerar resumos curtos e longos, com os dois modelos, já foram testados.
  - Por quê: os testes automáticos usam respostas de exemplo.
- [ ] **Testar a OpenRouter com uma chave real**
  - O quê: trocar para outro provedor e voltar, com as duas chaves. Conferir a rolagem da lista de modelos no app. Se der, usar também uma conta sem crédito. Conectar e gerar resumos, com modelos de empresas diferentes e um gratuito, já foram testados.
  - Por quê: os testes automáticos usam respostas de exemplo.
- [x] **Conectar outros provedores de IA**
  - O quê: um por vez, na mesma janela. Prontos: OpenAI, Claude, DeepSeek e OpenRouter.
  - Por quê: cada pessoa usa a conta que já tem.

## Modelo

```
- [ ] **Título curto**
  - O quê: o que deve acontecer.
  - Por quê: que problema resolve.
```
