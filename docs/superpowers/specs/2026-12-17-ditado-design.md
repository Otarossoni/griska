# Ditado: design

Data: 2026-12-17. Estado: aprovado em 2026-12-17.

Itens marcados com **(proposta)** são decisões de quem escreveu, para aprovar junto com o documento.

## Intenção

Transformar voz em texto, no próprio computador. O primeiro uso é escrever prompts falando: ditar, conferir e colar em outro programa.

## Objetivos

- Ir da fala ao texto pronto para colar com poucos cliques.
- Mostrar o texto aos poucos, frase a frase, nas pausas da fala.
- Permitir corrigir o texto, inclusive durante o ditado.

## Fora desta etapa

Atalho global, digitar direto em outro programa, exportar, Obsidian, escolha de modelo e escolha de idioma.

## O que seria um fracasso

- Impedir ou prejudicar a gravação de uma reunião.
- Perder ou desfazer o que a pessoa já ditou ou corrigiu.
- Guardar o áudio ditado ou enviar áudio ou texto para fora do computador.

## Abordagens

| | Como funciona | Troca |
|---|---|---|
| A | Só a tela "Ditado" | mais simples, mas exige abrir o Griska para começar |
| B | Tela e atalho global | mais rápido no dia a dia; no Wayland, depende do sistema |
| C | O texto entra sozinho no programa aberto | no Wayland, exige permissão especial; não dá para revisar antes |

**Decisão do usuário:** A, por enquanto. B pode vir depois, acionando o mesmo ditado.

## Comportamento

### Tela

Segue o protótipo "Griska — protótipo desktop", sem os seletores, "Salvar", "Exportar" e "Enviar ao Obsidian". O item "Ditado" da barra lateral passa a abri-la.

```
┌────────────────────────────────────────────────────────┐
│                        ● Ouvindo                       │
│ [Pausar] [Finalizar]   0:42          ▂▄▆▃▂▅▇▆▃▂▄▆▅▃▂▄▆ │
│                        PD100U ▂▄▆▃                     │
└────────────────────────────────────────────────────────┘
┌────────────────────────────────────────────────────────┐
│ Crie um componente de tabela com paginação. Use os     │
│ tokens que já existem no projeto.                      │
│                                                        │
│ ◌ Transcrevendo                     [Copiar] [Limpar]  │
└────────────────────────────────────────────────────────┘
```

| Situação | Painel |
|---|---|
| Baixando o modelo | spinner no lugar do microfone, "Baixando modelo 34%" |
| Download sem conexão | o mesmo spinner, "Sem conexão. Tentando de novo em breve." **(proposta)** |
| Modelo ausente e sem download em andamento | "Baixar modelo" **(proposta)** |
| Pronto | botão "Iniciar ditado", "Fale e o texto aparece abaixo" |
| Ouvindo | "Pausar" e "Finalizar", tempo, nível do microfone e onda dos últimos 9 segundos da voz |
| Pausado | "Retomar" e "Finalizar", com o tempo e a onda parados |
| Finalizando | spinner, "Finalizando transcrição…" |
| Gravação em andamento | microfone desativado, com o motivo |
| Sem microfone | microfone desativado, com o motivo |

**Decisão do usuário:** esta tela é só para ditar. A barra do topo não mostra "Nova gravação" nem a busca de gravações. A barra de gravação em andamento continua aparecendo, porque explica o bloqueio do ditado e permite parar a gravação.

### Ditar

- Usa o microfone escolhido no app. O áudio do sistema não entra.
- A captura começa logo no clique, mesmo enquanto o modelo é carregado na memória. Nada do que for dito nesse intervalo se perde. **(proposta)**
- O texto chega depois de cada pausa curta na fala. Quem fala sem parar recebe um trecho a cada 30 segundos, no máximo. **(proposta)**
- Pausar transcreve o que já foi dito e para de ouvir.
- Finalizar transcreve o que falta e copia o texto inteiro para a área de transferência, com o aviso "Texto copiado".
- Se nada foi dito, não copia nem avisa. **(proposta)**

### Texto

- É editável a qualquer momento. Cada trecho novo entra no fim, sem mover o cursor nem desfazer correções.
- Com um texto na tela, o painel oferece "Novo ditado", que começa do zero, e "Continuar", que acrescenta ao texto. "Limpar" esvazia a tela sem confirmação, porque o texto fica no histórico, e fica desativado durante o ditado.
- Trocar de tela não interrompe o ditado nem apaga o texto. A barra lateral mostra que há um ditado ativo. **(proposta)**
- Fechar o app esvazia a tela, mas o texto fica no histórico.

### Histórico

**Decisão do usuário:** funciona como o Win+V do Windows.

- Guarda os 15 ditados mais recentes e, além deles, até 10 fixados. O 16º recente apaga o mais antigo.
- Um texto novo só aparece na lista quando sai da tela: com "Limpar", "Novo ditado" ou ao abrir outro item. **(decisão do usuário)**
- Mesmo fora da lista, ele é salvo meio segundo depois de cada mudança, para não se perder se o app fechar. Nesse caso, aparece ao abrir o app de novo.
- Um item aberto a partir do histórico continua na lista, destacado. Editar ou continuar o texto atualiza o mesmo item, que volta ao topo.
- Os fixados vêm primeiro. Ao passar o mouse em um item, ou com o teclado, aparecem "Copiar", "Editar", "Fixar" e "Excluir". **(decisão do usuário)**
- Clicar no item só copia. "Editar" o abre na tela, e fica desativado durante um ditado.
- "Limpar histórico" pede confirmação e mantém os fixados.
- Fica em `dictations.json`, na pasta de dados do app, e continua lá depois de fechar o app. **(proposta)**
- Fica ao lado do texto quando a área da tela tem 960 px ou mais. Em espaços menores, abre por cima, pelo botão "Histórico". **(proposta)**

### Convivência com o resto do app (proposta)

- **Gravar tem prioridade.** Iniciar uma gravação durante um ditado finaliza o ditado e mantém o texto. A gravação não espera a transcrição do trecho final.
- A transcrição de uma gravação pausa durante o ditado e continua depois, como já faz durante uma gravação. Assim, só há um modelo na memória (cerca de 2 GB).
- Iniciar um ditado fecha o player, para o áudio não entrar pelo microfone.
- Se o microfone for desconectado, o ditado é finalizado, o texto fica e o app avisa.
- Se o modelo falhar, o ditado termina, o texto já transcrito fica e o app avisa.

## Modelo

- É o mesmo Parakeet da transcrição, na mesma pasta, com o mesmo download.
- O app já baixa o modelo ao abrir. A tela só mostra esse progresso, que continua também na barra lateral.
- O download só para de tentar sozinho quando há um erro que não é de conexão, como falta de espaço. "Baixar modelo" tenta de novo sem reabrir o app.
- O modelo sai da memória quando o ditado termina. **(proposta)**

## Construção (proposta)

- Um módulo `dictation` no Rust, dono do estado: baixar, pronto, ouvindo, pausado e finalizando. A interface envia comandos e recebe eventos de estado, nível e trecho de texto.
- Uma thread captura o áudio e outra transcreve, para a captura nunca esperar o modelo.
- Reaproveita a abertura de dispositivos do gravador, `resample.rs` para 16 kHz, `Engine` e as regras de texto de `transcript.rs`. O corte em pausas curtas é novo, porque `chunks.rs` junta cerca de 30 segundos antes de cortar.
- Fila, pausa e exclusividade do modelo continuam no `Transcriber`: o ditado conta como motivo de pausa, igual a uma gravação.
- O texto fica no `App`, acima das telas, para sobreviver à navegação.
- A cópia automática é feita pelo Rust, com o plugin oficial do Tauri, porque o navegador pode recusar uma cópia que não vem direto de um clique.

## Testes

- Automatizados, sem o modelo: corte nas pausas e no limite de tempo, silêncio, ordem dos trechos, pausar e retomar, finalizar com trecho pendente, gravação iniciada durante o ditado, perda do microfone, falha do modelo e pausa da transcrição de gravações.
- Manuais, no Linux: ditar um prompt real em português com termos em inglês, editar durante o ditado, colar em outro programa, trocar de tela e abrir sem o modelo.
- Pendente: Windows.

**Risco a testar primeiro:** a qualidade em frases curtas e com termos em inglês ("commit", "deploy"). Se for ruim, voltamos a conversar antes de fazer a tela.

**Resultado, em 2026-12-17:** o usuário ditou prompts reais no Linux. "commit", "branch", "deploy" e "pull request" saíram certos. Nomes próprios erram, e uma pausa no meio de uma frase pode gerar pontuação a mais.

## A cargo de quem implementa

Duração exata da pausa que corta uma frase, limite de silêncio, nomes internos e detalhes visuais, seguindo o protótipo, `src/styles/tokens.css` e os componentes existentes. Ao terminar, atualizar `README.md` e incluir o atalho global em `docs/PENDENCIAS.md`.
