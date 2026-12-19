# Configurações de gravação: design

Data: 2026-12-18. Estado: aprovado em 2026-12-18.

Itens marcados com **(proposta)** são decisões de quem escreveu, aprovadas junto com o documento.

## Intenção

Completar a aba "Gravação" das configurações: deixar a pessoa definir o nome das novas gravações e, se quiser, confirmar antes de parar.

## A aba

```
Formato do arquivo                   [FLAC | WAV]
Nome padrão das gravações (i)        [Gravação {date}, {time}  ]
  Ex.: Gravação 18 dez, 22:50
Transcrever automaticamente          [ligado]
Confirmar antes de parar             [desligado]
```

"Formato do arquivo" e "Transcrever automaticamente" já existem e não mudam.

## Nome padrão das gravações

- **Variáveis:** `{date}` e `{time}`, em inglês em todos os idiomas. São o dia e a hora em que a gravação começou.
- **Resultado:** a data sai no idioma do app ("18 dez", "Dec 18"), e a hora segue o "Formato de hora".
- **Padrão inicial:** o nome usado hoje, que acompanha o idioma até a pessoa editar.
- **Campo vazio:** volta ao padrão inicial.
- **Variável desconhecida:** fica como texto, e o exemplo mostra isso na hora.
- **Sem variáveis:** permitido. As gravações ficam com nomes iguais.
- **Tamanho:** o nome final tem no máximo 120 caracteres, como ao renomear. **(proposta)**
- **Quando vale:** nas próximas gravações. As antigas não mudam de nome.
- **Salvar:** ao sair do campo ou com Enter, e não a cada letra. Esc desfaz a edição. O exemplo muda enquanto a pessoa digita. **(proposta)**
- **Gravação com dados danificados:** continua recebendo o nome inicial, e não o da configuração, porque o nome original se perdeu. **(proposta)**

O "i" abre um balão ao lado do campo. Ele mostra cada variável, o que ela significa e um exemplo. Clicar em uma variável a insere onde está o cursor.

## Confirmar antes de parar

- Desligado por padrão.
- Ligado, os botões de parar do app e o item "Parar gravação" da bandeja perguntam antes. Pela bandeja, a janela abre para mostrar a pergunta.
- A gravação continua enquanto a pergunta está na tela. Se ela terminar por outro motivo, a pergunta fecha. **(proposta)**
- O app não pergunta quando ele mesmo precisa parar: disco quase cheio, 12 horas ou dispositivos perdidos.
- Sair do app durante uma gravação já pergunta hoje, e continua igual. Não há uma segunda pergunta.

## Fora desta etapa

- **Opus:** perde qualidade e exige uma biblioteca em C.
- **Qualidade do áudio:** para voz, a diferença não se ouve. Continua em 48 kHz, 16 bits.
- **Faixas separadas como opção:** as faixas são sempre separadas, porque a transcrição e o player dependem disso.

## O que seria um fracasso

- Uma gravação não começar, ou se perder, por causa do nome escolhido.
- A pergunta impedir o app de parar sozinho e salvar.
- O exemplo mostrar um nome diferente do que a gravação recebe.

## Abordagens

| | Nome | Troca |
|---|---|---|
| A | Variáveis em inglês, iguais em todos os idiomas | o padrão salvo sobrevive à troca de idioma, mas é preciso conhecer os nomes |
| B | Variáveis traduzidas | mais naturais, mas exigem converter o texto a cada troca de idioma |
| C | Só o começo do nome, com data e hora automáticas | impossível errar, mas não deixa mudar a ordem nem tirar a data |

**Decisão do usuário:** A, com o balão de ajuda para não ser preciso decorar os nomes. O balão foi preferido a uma modal, que cobriria o campo e o exemplo.

## Construção (proposta)

- O nome é montado só no Rust. O exemplo da tela vem da mesma função, para os dois nunca divergirem.
- `Settings` ganha o padrão do nome, vazio quando segue o inicial, e a opção de confirmar. Arquivos de configuração antigos continuam válidos.
- Textos novos nos 7 idiomas.

## Testes

- Automatizados: troca das variáveis, campo vazio, variável desconhecida, limite de tamanho, configurações antigas e a pergunta ao parar, ligada e desligada.
- Manuais, no Linux: parar pelo app e pela bandeja com a opção ligada, inclusive com a janela escondida.
