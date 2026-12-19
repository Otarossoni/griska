# Gravação de reuniões: design

Data: 2026-12-16. Estado: aprovado em 2026-12-16.

Itens marcados com **(proposta)** são decisões técnicas de quem escreveu, aprovadas junto com o documento.

## Intenção

Gravar reuniões com o microfone e o áudio do sistema em faixas separadas, para ouvir e, na etapa seguinte, transcrever sabendo o que foi dito pelo usuário e o que veio dos outros participantes. Tudo fica no computador.

## Objetivos

- Gravar as duas fontes ao mesmo tempo, alinhadas no tempo.
- Não perder o que já foi gravado se um dispositivo sumir, o disco encher ou o app cair.
- Listar, ouvir, renomear e excluir gravações reais.
- Deixar o usuário escolher entre FLAC e WAV.

## Fora desta etapa

Transcrição, corte de áudio, escolha da pasta, atalhos globais e notificações do sistema operacional. Estão em `docs/PENDENCIAS.md`.

## O que seria um fracasso

- Apagar áudio sem ter certeza de que existe uma cópia válida.
- Mostrar que está gravando quando nenhum áudio está sendo salvo.
- Faixas que se desalinham ao longo de uma reunião longa.

## Restrições

- Windows e Linux (PulseAudio, ou PipeWire pelo servidor PulseAudio), Rust 1.90, Tauri 2.12.
- Só bibliotecas em Rust para gravar e converter áudio, além das que o projeto já usa.

## Abordagens

| | Caminho | 1 hora, duas faixas | Troca |
|---|---|---|---|
| A | WAV do começo ao fim | ~690 MB | simples, mas ocupa muito disco |
| B | WAV durante, FLAC ao parar | ~300 MB (estimativa) | sem perda, com conversão no fim |
| C | WAV durante, Opus ao parar | ~30 MB | com perda, e exige biblioteca em C |

**Decisão:** A e B, à escolha do usuário em Configurações. C foi descartado. Um único arquivo estéreo, com uma fonte em cada canal, também foi descartado porque dificulta ouvir e transcrever cada lado.

## Comportamento

### Iniciar
- "Iniciar gravação", "Nova gravação" e "Iniciar primeira gravação" começam na hora, com os dispositivos selecionados.
- Com uma só fonte disponível, grava só ela. Sem nenhuma, os botões ficam desativados.
- Se uma das fontes falhar ao abrir, grava a outra e avisa. Se as duas falharem, não cria gravação e mostra o erro.
- Com menos de 1 GB livre, não inicia e explica o motivo. **(proposta)**
- Só existe uma gravação por vez.

### Durante
- O tempo, os níveis reais de cada fonte e o botão "Parar" ficam visíveis em qualquer tela.
- A troca de dispositivos fica bloqueada.
- A gravação usa o dispositivo resolvido no início, mesmo que o padrão do sistema mude depois. **(proposta)**
- Se um dispositivo for desconectado, sua faixa segue em silêncio, a outra continua e o app avisa. Não há reconexão automática. **(proposta)**
- Se todas as fontes forem perdidas, o app para e salva. **(proposta)**
- Com menos de 500 MB livres, ou com 12 horas de gravação, para, salva e avisa dentro do app. O limite de 12 horas evita passar do tamanho máximo de um WAV (4 GB). **(proposta)**

### Pausar, dar nome e descartar
- Pausar congela o tempo e as ondas. O que for dito na pausa não é salvo. Para o fim dela não entrar, a gravação só recomeça 50 ms depois de "Retomar". As duas faixas continuam alinhadas.
- Os dispositivos ficam abertos durante a pausa, para retomar na hora e sem risco de falha. Por isso, o sistema continua mostrando que o microfone está em uso.
- A pausa não conta para o limite de 12 horas. O aviso de disco quase cheio continua valendo, e parar durante a pausa funciona como sempre.
- O nome pode ser mudado durante a gravação, no banner da tela "Início".
- "Descartar" fica no mesmo banner e sempre pergunta antes. Apaga o áudio definitivamente, sem passar pela biblioteca.
- A barra das outras telas também pausa e retoma, mas não descarta.
- O menu da bandeja tem "Pausar gravação", que vira "Retomar gravação" durante a pausa e fica desativado sem gravação. Não abre a janela. **(decisão do usuário)**

### Parar
- Os arquivos WAV são finalizados e a gravação aparece na biblioteca.
- Em FLAC, ela aparece como "Convertendo". Já pode ser ouvida, mas só pode ser excluída no fim da conversão. **(proposta)**

### Acompanhar a gravação
- O banner da tela "Início" mostra sempre os dois dispositivos, no mesmo lugar. Parado, cada um tem "Alterar". Gravando, cada um tem sua onda, e o banner mostra o tempo e "Parar gravação".
- Iniciar uma gravação, de qualquer lugar, leva para essa tela. Nas outras, uma barra no topo mostra a gravação em andamento.
- No menu da bandeja, "Nova gravação" abre o app já gravando. Durante a gravação, vira "Parar gravação". Durante um ditado, fica desativada, para não interrompê-lo.
- Logo abaixo, "Novo ditado" abre a tela "Ditado" já ditando. Durante o ditado, vira "Finalizar ditado", que copia o texto. Durante uma gravação, fica desativado, porque o microfone está em uso. **(decisão do usuário)**

### Fechar a janela
- O X só esconde a janela. O app continua na bandeja do sistema, e uma gravação ou um ditado em andamento também. Se uma gravação estiver tocando, ela pausa.
- Clicar no ícone da bandeja, ou abrir o app de novo, mostra a janela. "Sair", no menu do ícone, fecha o app.
- Se o sistema não tiver bandeja, o X fecha o app.

### Sair do app
- Gravando: o app pergunta. Ao confirmar, para, salva o WAV e fecha. A conversão para FLAC fica para a próxima abertura.
- Convertendo: fecha sem perguntar e recomeça a conversão na próxima abertura. **(proposta)**

### Recuperação
- Ao abrir, o app procura gravações interrompidas, corrige o WAV, calcula a duração e as marca como "Recuperada".
- No máximo os últimos 2 segundos podem se perder quando só o app cai. Em queda de energia, a perda pode ser maior. **(proposta)**
- Uma gravação que não pode ser lida é mantida em disco e aparece com erro. Nunca é apagada automaticamente.

### Biblioteca e reprodução
- A gravação fictícia e a pasta `mocks/` saem.
- Busca, filtros, ordenação e visualizações atuais continuam, agora com dados reais.
- O nome inicial é "Gravação 16 dez, 14:30". Renomear muda só o título, não a pasta.
- Excluir pede confirmação e apaga a pasta definitivamente.
- O botão "Filtros" reúne período, duração e transcrição. Na tela ficam só os filtros ativos, que podem ser removidos um a um. **(decisão do usuário)**
- Período e duração também aceitam um intervalo em "Personalizado", que substitui as opções prontas do grupo. Um campo vazio é sem limite. **(decisão do usuário)**
- Abrir uma gravação com erro mostra um aviso de que ela está corrompida e pergunta se a pessoa quer excluí-la. Não há filtro para isso, porque é raro. **(decisão do usuário)**
- Várias gravações podem ser selecionadas e excluídas com uma única confirmação. "Selecionar todas" vale só para as que aparecem com a busca e os filtros atuais. **(decisão do usuário)**
- Abrir uma gravação mostra o player: tocar, pausar, avançar e silenciar cada faixa. As faixas tocam juntas.
- Não é possível ouvir uma gravação enquanto outra está sendo feita, porque o som entraria na faixa do sistema. **(proposta)**

### Configurações
- Nova tela com "Formato do arquivo": FLAC (padrão) ou WAV.
- Vale para as próximas gravações. O formato é fixado quando a gravação começa.

```
Gravando                               Configurações
┌──────────────────────────────────┐   ┌──────────────────────────────────┐
│ ● 12:47              [■ Parar]   │   │ Formato do arquivo               │
│ Microfone  ▂▅▇▃▁  PD100U Mono    │   │ (•) FLAC  menor, sem perda       │
│ Sistema    ▁▃▅▂▁  fifine Headset │   │ ( ) WAV   maior, sem conversão   │
└──────────────────────────────────┘   └──────────────────────────────────┘

Gravação 16 dez, 14:30                          [Renomear] [Excluir]
▶ ───●────────────────── 03:12 / 42:10    Microfone 🔊   Sistema 🔊
```

## Arquivos em disco (proposta)

Pasta de dados local do app, a mesma que o indicador de armazenamento já mede:

```
recordings/
└── 2026-12-16T14-30-05/
    ├── metadata.json
    ├── microphone.flac   (ou .wav)
    └── system.flac       (ou .wav)
```

- `metadata.json` guarda versão do formato, id, título, início, duração, formato escolhido, estado, faixas, dispositivos, avisos e as amplitudes do desenho da onda.
- Estados: `recording`, `converting`, `ready` e `failed`. A marca "Recuperada" é um campo à parte.
- As configurações ficam em `settings.json`, na pasta de configuração do app. Arquivo ausente ou inválido equivale ao padrão.
- Os dois JSON são gravados em arquivo temporário e depois renomeados, para nunca ficarem pela metade.
- Não há banco de dados: a biblioteca é a leitura das pastas.

## Construção (proposta)

### Captura
- `cpal`, já usado no projeto. O áudio do sistema vem da fonte `.monitor` da saída escolhida no Linux e do loopback da saída no Windows. Os monitores continuam fora da lista de microfones.
- Cada faixa é salva em mono, 48 kHz, 16 bits. Outras taxas e canais são convertidos antes de gravar.
- O callback de áudio só copia amostras para um buffer. Outra thread converte, mede o nível e escreve em disco.
- As faixas compartilham o mesmo instante zero e um relógio monotônico. Se uma faixa ficar atrás do relógio, recebe silêncio; se ficar à frente, o excesso é descartado. Isso cobre dispositivos com relógios diferentes e o loopback do Windows, que não entrega dados quando nada toca. O desvio máximo aceito é de 100 ms.
- O cabeçalho do WAV é atualizado a cada 2 segundos.

### Conversão para FLAC
Uma faixa por vez:
1. Conferir se há espaço livre para outra cópia do tamanho do WAV. Se não houver, manter o WAV e avisar.
2. Gerar o FLAC com nome temporário.
3. Decodificar o FLAC e comparar todas as amostras com o WAV.
4. Se forem iguais, dar ao FLAC o nome final, atualizar `metadata.json` e só então apagar o WAV.
5. Se algo falhar, apagar o FLAC temporário, manter o WAV e avisar. A gravação fica `ready`, em WAV.

### Reprodução
No Rust, com `cpal`, e não no `<audio>` da webview. Assim as duas faixas saem do mesmo stream, sempre sincronizadas, sem depender dos codecs da webview de cada sistema nem abrir a CSP.

### Divisão do backend
- `audio.rs`: dispositivos, como hoje.
- Captura: abre as fontes e entrega amostras.
- Escrita: alinhamento, níveis e WAV.
- Conversão: FLAC e conferência.
- Biblioteca: pastas, metadados, renomear, excluir e recuperar.
- Player e configurações.

O Rust é o dono do estado. A interface envia comandos e recebe eventos de estado, níveis (cerca de 10 por segundo) e posição do player. Se a interface recarregar, ela consulta o estado atual. O frontend nunca envia caminhos de arquivo, só ids, que o backend valida.

## Testes

- Automatizados, sem dispositivo de áudio: alinhamento com atraso, adiantamento e lacunas; conversão de canais e taxa; recuperação de WAV interrompido; conversão para FLAC com sucesso e com falha, conferindo que o WAV permanece; metadados e configurações inválidos; ids maliciosos.
- Manuais, no Linux: gravar com som no sistema e no microfone, desconectar um dispositivo, encerrar o processo à força, fechar a janela gravando e ouvir o resultado.
- O Windows precisa de teste em uma máquina real. Até lá, o suporte a ele fica como não verificado.

## A cargo de quem implementa

Escolha das bibliotecas de WAV, FLAC e conversão de taxa, dentro das restrições; nomes internos; e detalhes visuais, seguindo `src/styles/tokens.css` e os componentes existentes.
