# Avisos no canto da janela

## Intenção

A faixa amarela no topo mostra todo aviso como alerta, inclusive "salvo em tal lugar", e o usuário não gosta do visual. Os avisos passam para caixas pequenas no canto da janela, que dizem se deu certo ou se há um problema.

## Objetivos

- Caixas compactas no canto inferior direito da janela principal, com ícone, texto e botão de fechar.
- Dois tipos:
  - **Sucesso** (✓, cor `primary`): some sozinho em 5 s. O tempo pausa com o mouse em cima ou com o foco.
  - **Problema** (⚠, cor `warning`): fica até a pessoa fechar.
- No máximo 3 na tela. Quando chega um quarto, o mais antigo sai.
- Leitores de tela anunciam cada aviso, como hoje.

## Fora do escopo

- Separar alerta de erro (amarelo e vermelho). Exigiria tipar cada aviso do Rust, e os dois pedem a mesma reação: ler e fechar.
- Notificações do sistema operacional. Já estão nas pendências.
- O aviso fora da janela (`show_failure`, na pílula), que não muda.

## Abordagens

1. **Caixa no canto, com tipo.** Escolhida.
2. Caixa no canto, sem tipo. Mais barata, mas a confirmação continuaria exigindo um clique.
3. Faixa no topo, com tipo. O usuário não gosta do formato.

Um modal no centro foi descartado: bloqueia a tela a cada confirmação.

## Como fica

- Biblioteca: `@radix-ui/react-toast`, MIT. O app já usa Radix nos diálogos, e ela cuida do anúncio, da pausa e do Esc. Rodar `pnpm licenses:update`.
- Tudo é **problema** por padrão. Os avisos do Rust (evento `notice`) e os erros do React continuam como estão e viram problemas sem mudar nada.
- Só os quatro comandos de pasta e arquivo podem dar sucesso: `export_recordings`, `back_up_recordings`, `import_backup` e `save_markdown`. Em vez de um texto, passam a devolver `{ message, isComplete }`. `isComplete` é falso quando algo ficou de fora ("1 de 2…"), e aí o aviso é um problema.
- `NoticeBar` sai. O estado de `App.tsx` passa de um texto para uma lista de avisos `{ id, kind, message }`. Trocar o idioma continua limpando a lista.

Tamanho, para não ficar grande:

```
┌─────────────────────────────────────┐
│ ✓  Transcrição salva em Markdown: ✕ │
│    ~/Documentos/Reunião.md          │
└─────────────────────────────────────┘
```

- Largura máxima de 360 px, texto `text-sm`, espaço interno pequeno, borda e fundo `surface` como os cards. Um caminho longo quebra em várias linhas.
- 16 px de distância da borda da janela, 8 px entre caixas.
- Entra deslizando de leve, e só aparece sem animação quando o sistema pede menos movimento.

## Decisões minhas, a conferir

- 5 s para o sucesso.
- O canto inferior direito, longe do título e da barra lateral.
- O amarelo `warning` para problemas, como hoje, mas só neles.
