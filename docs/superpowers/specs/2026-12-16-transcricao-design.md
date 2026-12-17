# Transcrição: design

Data: 2026-12-16. Estado: aprovado em 2026-12-16.

Itens marcados com **(proposta)** são decisões de quem escreveu, para aprovar junto com o documento.

## Intenção

Transformar cada gravação em texto, no próprio computador, sabendo o que foi dito pelo usuário e o que veio dos outros participantes. O app será distribuído como executável para Linux e Windows.

## Objetivos

- Transcrever por um botão ou automaticamente, conforme a configuração.
- Rodar bem em notebooks básicos, sem placa de vídeo, sem abrir mão da precisão.
- Não exigir que a pessoa instale nada à parte.

## Fora desta etapa

Exportar, editar o texto, clicar numa fala para ir ao áudio, manter só a transcrição, diferenciar os participantes remotos entre si, escolher o modelo, usar a placa de vídeo e o wizard de instalação.

## O que seria um fracasso

- Perder ou alterar o áudio por causa da transcrição.
- Prejudicar uma gravação em andamento.
- Enviar áudio ou texto para fora do computador. A única conexão é o download do modelo.
- Atribuir ao usuário o que outra pessoa disse.

## Abordagens

Números em português, no processador de um notebook (Ryzen 4750U), do comparativo em https://models.handy.computer/languages/pt.

| | Modelo | Erro por palavra | Velocidade | Troca |
|---|---|---|---|---|
| A | Parakeet TDT 0.6B v3 | 4,96% | 13,7× | um pouco menos preciso que B, muito mais rápido |
| B | Whisper large-v3-turbo | 4,17% | 1,4× | ocuparia um notebook básico por mais de 1 hora a cada reunião de 1 hora |
| C | A e B, à escolha | | | dobra integração, download e testes |

**Decisão do usuário:** A, por enquanto. O código que chama o modelo fica isolado, para permitir trocar depois.

### O que o teste mostrou

Uma gravação real de 23 segundos, com `transcribe-rs` 0.3.11 e o modelo int8, só no processador do computador de desenvolvimento:

- O texto em português brasileiro saiu quase todo correto, com pontuação.
- A velocidade foi de 48×, ou 21× limitada a 4 threads. Isso não substitui um teste em um notebook básico.
- O uso de memória chegou a 1,9 GB.
- **Eco:** o microfone captou o vídeo que saía das caixas de som. As mesmas frases apareceram nas duas faixas.
- Faltou o espaço antes de alguns números ("acabar22").
- Cortar o áudio em pontos fixos de 30 segundos estragou uma frase.

## Comportamento

### Botão

Fica ao lado de "Abrir pasta", em verde:

| Situação | Botão |
|---|---|
| Sem transcrição | "Transcrever" |
| Baixando o modelo | spinner, "Baixando modelo 34%" **(proposta)** |
| Na fila ou pausada | spinner, "Aguardando" **(proposta)** |
| Transcrevendo | spinner, "Transcrevendo" |
| Pronta | "Ver Transcrição", que rola a tela até o texto |

- Fica desativado enquanto o áudio está sendo convertido e não aparece em gravações com erro. **(proposta)**
- Se falhar, volta para "Transcrever" e o app mostra o motivo. **(proposta)**
- O modo automático usa os mesmos estados.

### Configurações

Novo grupo "Transcrição": "Manual" ou "Automática". O padrão é "Manual", para não processar nada sem a pessoa pedir. **(proposta)**

No modo automático, a transcrição começa quando o áudio termina de ser processado: depois da conversão, em FLAC, ou depois de salvar, em WAV. Gravações antigas continuam manuais. **(proposta)**

### Texto

Aparece abaixo de "Fontes de áudio", na íntegra:

```
Transcrição
┌──────────────────────────────────────────────────────┐
│ 00:01  Você           Boa! Testando a gravação.      │
│ 00:08  Participantes  Esse ano eu vi o mundo acabar… │
│ 00:18  Você           Show de bola!                  │
└──────────────────────────────────────────────────────┘
```

- Microfone é "Você" e sistema é "Participantes". As falas ficam em ordem de horário, e as seguidas da mesma pessoa são agrupadas. **(proposta)**
- O texto pode ser selecionado e copiado.
- Sem nenhuma fala, mostra "Nenhuma fala encontrada". **(proposta)**

### Eco (proposta)

Uma frase do microfone é descartada quando coincide no tempo com uma da faixa do sistema e o texto é quase igual. Na dúvida, a frase fica: repetir é melhor que perder uma fala. Só o texto é afetado, nunca o áudio.

### Fila e interrupções (proposta)

- Uma transcrição por vez, na ordem dos pedidos.
- Enquanto há uma gravação em andamento, a transcrição pausa no próximo trecho e continua depois.
- Ao fechar o app, a transcrição é interrompida sem perguntar e recomeça na próxima abertura.
- Excluir a gravação cancela a transcrição dela.

## Modelo

- O programa que executa o modelo vai dentro do executável, que cresce cerca de 27 MB.
- O modelo, de cerca de 670 MB, é baixado uma única vez, assim que o app é aberto pela primeira vez, mesmo no modo manual, porque ainda não há wizard. Decisão do usuário, que substitui o download na primeira transcrição.
- O progresso aparece na barra lateral, acima de "Armazenamento", que não muda, e no botão de uma gravação que espere por ele. Dá para gravar enquanto isso: o download pausa durante a gravação, para não disputar a internet com a reunião.
- Sem internet, o download na abertura tenta de novo a cada 30 segundos, sem avisos. Sem espaço em disco, avisa uma vez e só tenta de novo na próxima abertura ou transcrição.
- Se alguém pedir uma transcrição antes do fim, ela continua o mesmo download.
- O download é uma função independente da tela e da transcrição. O futuro wizard poderá chamá-la ou já entregar os arquivos na mesma pasta.
- Antes de baixar, o app confere o espaço livre. Um download interrompido continua de onde parou. Cada arquivo só recebe o nome final depois de conferido por SHA-256, com versão fixa na origem. **(proposta)**
- Sem internet durante uma transcrição, o app avisa e mantém o botão "Transcrever".
- A licença do modelo é CC-BY-4.0 e exige atribuição à NVIDIA, que fica junto da opção em Configurações.

## Construção (proposta)

- `transcribe-rs` com `onnx`, só no processador. O modelo sai da memória quando a fila acaba.
- Áudio lido do arquivo final em partes, convertido para 16 kHz com o `resample.rs` existente, sem carregar a reunião inteira na memória.
- Trechos de até cerca de 30 segundos, cortados em pausas. Trechos em silêncio são pulados.
- O texto fica em `transcript.json`, na pasta da gravação, com versão do formato, modelo e falas (faixa, início, fim e texto). É gravado em arquivo temporário e depois renomeado, e não conta no tamanho do áudio.
- `metadata.json` ganha o estado da transcrição: nenhuma, pendente ou pronta. Sem o campo, equivale a nenhuma, para as gravações atuais continuarem abrindo.
- Uma thread própria, separada da conversão. O progresso chega à interface por evento, e ela pode consultar o estado atual ao recarregar.
- O Rust continua dono do estado. A interface só envia ids.

## Testes

- Automatizados, sem o modelo: cortes em pausas, ordem e agrupamento das falas, eco, espaço antes de números, metadados antigos, fila, cancelamento, retomada e download interrompido ou corrompido.
- Manuais, no Linux: modos manual e automático, em FLAC e em WAV, fechar no meio, gravar durante uma transcrição e ficar sem internet.
- Pendentes: Windows em uma máquina real, um notebook básico e uma reunião longa. Até lá, ficam como não verificados. Também falta conferir a versão mínima do Linux exigida pelo executável.

## A cargo de quem implementa

Biblioteca de download, limites de silêncio e de semelhança do eco, nomes internos e detalhes visuais, seguindo `src/styles/tokens.css` e os componentes existentes.
