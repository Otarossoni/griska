# Exportar a transcrição em Markdown

## Intenção

Ter uma exportação padrão em Markdown, fácil de ler para pessoas e para IAs. A pessoa gera o arquivo quando quiser, na tela da gravação. A integração com o Obsidian virá depois, com um formato próprio, e não depende deste arquivo.

## Objetivos

- Um botão `.md` no cabeçalho da transcrição, à direita do título. Ao passar o mouse, mostra "Exportar Markdown".
- Ao clicar, abre "Salvar como" com `<nome da gravação>.md` e grava a transcrição nesse arquivo.

## Fora do escopo

- SRT (o usuário descartou).
- Gerar o Markdown sozinho, ao fim da transcrição ou na exportação de gravações. A exportação continua com áudio e `transcript.txt`.
- O formato da integração com o Obsidian.

## Abordagens

A primeira versão gerava o `.md` dentro da exportação de gravações. O usuário pediu outra coisa: uma ação manual, só da transcrição, num botão discreto na tela da gravação.

1. **Ícone `.md` no cabeçalho, com dica ao passar o mouse.** Escolhida. Discreto e onde a pessoa lê a transcrição.
2. Botão com texto "Salvar .md". Recusado: grande demais para o canto.
3. Copiar o Markdown para a área de transferência. Fica para depois, se fizer falta.

## Como fica

- `src-tauri/src/export.rs`: `save_markdown(library, id, file)` e `markdown_file_name(title, id)`, que reaproveitam `as_markdown` e o nome seguro das pastas exportadas.
- `src-tauri/src/commands.rs`: comando `save_markdown`, com o diálogo de salvar do `tauri-plugin-dialog`. Devolve um aviso com o caminho, ou nada se a pessoa cancelar.
- `TranscriptView`: botão com `aria-label` e `title`, como o botão Copiar do histórico do ditado. Fica ativo mesmo com o player bloqueado.

```markdown
# Reunião de pauta

- **Data:** 2026-12-21 14:30
- **Duração:** 42:10

## Transcrição

**[0:03] Você:** Bom dia, vamos começar pela pauta.

**[0:08] Participantes:** Pode ser.
```

- Os rótulos seguem o idioma do app. Sem falas, a seção mostra `no_speech`.

## Decisões minhas, a conferir

- Sem cabeçalho YAML: é mais útil para o Obsidian, que terá formato próprio.
- `\`, `*`, `_`, `` ` ``, `[`, `]`, `<` são escapados com `\`, para o texto sair igual ao dito.
- O ícone é o texto `.md` em fonte monoespaçada: o lucide não tem ícone de Markdown.
