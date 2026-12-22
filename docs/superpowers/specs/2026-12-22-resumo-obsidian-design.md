# Enviar o resumo ao Obsidian

## Intenção

Levar o resumo de uma gravação ao Obsidian com as mesmas funções que a transcrição já tem. Quem quiser só o resumo no vault consegue ter só ele.

## Abordagens

1. **Uma nota para cada um.** Escolhida pelo usuário. O resumo é uma segunda nota, com link para a da transcrição.
2. Tudo na mesma nota. O resumo costuma ficar pronto depois do envio da transcrição, e o app teria que mexer em uma nota que já é da pessoa e pode ter sido editada. Também não permite ter só o resumo.

## Como funciona

- **Aba Resumo:** com um vault conectado e um resumo pronto, mostra "Enviar ao Obsidian". Depois do envio, "Abrir no Obsidian" e, no menu Exportar, "Reenviar ao Obsidian". Não depende de haver um provedor de IA conectado.
- **Substituir e nota não encontrada:** as mesmas perguntas da transcrição.
- **"Gerar de novo":** não altera uma nota já enviada, mesmo com o envio automático. A pessoa reenvia e confirma.
- **Nome:** `2026-12-22 Lançamento - Resumo.md`, com a palavra no idioma do app, na mesma pasta das transcrições. Uma nota já enviada mantém a palavra do idioma em que foi criada.
- **Envio automático:** duas opções independentes, uma para as transcrições e outra para os resumos. A dos resumos começa **desligada**. Ela vale para todo resumo que fica pronto, pedido pela pessoa ou gerado sozinho. Ligar a opção não envia os resumos antigos.
- **Vault fora do ar:** o resumo fica pendente e é enviado depois, como a transcrição. Um pendente só é enviado com a opção dele ligada.
- **Modelo:** um segundo arquivo, só para os resumos, com `{{summary}}`. Sem a tag, o resumo vai para o fim da nota.

## A nota

```markdown
---
title: "Resumo - Lançamento"
date: 2026-12-22T14:30:00
duration: "42:10"
tags:
  - griska
griska_summary_id: "…"
transcript: "[[Griska/2026-12-22 Lançamento]]"
---

Visão geral.

## Decisões

- Lançar no dia 15.
```

- `griska_summary_id` é diferente de `griska_id`, para o app nunca confundir as duas notas.
- `transcript` só existe se a nota da transcrição estiver no mesmo vault, onde o app a deixou. Reenviar o resumo atualiza o link. Quando o reenvio da transcrição muda o nome da nota dela, o app troca só essa propriedade na nota do resumo.
- Com um modelo da pessoa, as duas propriedades também são acrescentadas.
- O texto da IA é escapado, como o da transcrição.

## O que não pode acontecer

- Substituir uma nota sem a pessoa confirmar.
- Enviar a transcrição de quem escolheu só o resumo, ou o contrário.
- Começar a enviar resumos de quem já usa o envio automático das transcrições.
- Uma falha no Obsidian perder o resumo ou impedir que ele apareça no app.

## Fora do escopo

- Acrescentar na nota da transcrição um link para o resumo. O Obsidian já mostra a ligação nos backlinks.
- Pasta separada para os resumos.
- Enviar de uma vez os resumos antigos.
