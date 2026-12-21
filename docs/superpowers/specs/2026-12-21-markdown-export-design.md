# Exportar a transcrição em Markdown

## Intenção

Ter uma exportação padrão em Markdown, fácil de ler para pessoas e para IAs. A integração com o Obsidian virá depois, com um formato próprio, e não depende deste arquivo.

## Objetivos

- Cada pasta exportada passa a ter um `transcript.md` ao lado do `transcript.txt`.
- O Markdown tem a mesma informação do TXT, organizada com título, metadados e falas.

## Fora do escopo

- SRT (o usuário descartou).
- Escolher o formato ou exportar só a transcrição.
- O formato da integração com o Obsidian.
- Mudar o `transcript.txt`.

## Abordagens

1. **Gerar o `.md` ao lado do `.txt`.** Escolhida. Não muda a tela, não quebra nada, e o TXT pode sair depois com uma linha.
2. Trocar o TXT pelo Markdown. Pasta mais limpa, mas o `.md` abre mal com dois cliques no Windows.
3. Deixar a pessoa escolher o formato. Acrescenta tela e decisão por só dois formatos.

## Como fica

Só em `src-tauri/src/export.rs`, junto do `as_text`. O `.md` é gravado só quando a gravação tem transcrição, como o TXT, e dentro da mesma pasta parcial, para que uma falha não deixe meia exportação.

```markdown
# Reunião de pauta

- **Data:** 2026-12-21 14:30
- **Duração:** 42:10

## Transcrição

**[0:03] Você:** Bom dia, vamos começar pela pauta.

**[0:08] Participantes:** Pode ser.
```

- Os rótulos (Data, Duração, Transcrição) seguem o idioma do app, como "Você" e "Participantes" no TXT. Entram como textos novos nos 7 arquivos de `src-tauri/src/i18n/`.
- Sem falas, a seção mostra o mesmo aviso do TXT (`no_speech`).
- A duração vem de `duration_seconds`, no formato de `format_duration`.

## Decisões minhas, a conferir

- Sem cabeçalho YAML (front matter): é mais útil para o Obsidian, que terá formato próprio.
- Caracteres do título e das falas que mudariam a formatação (`\`, `*`, `_`, `` ` ``, `[`, `]`, `<`) são escapados com `\`, para o texto sair igual ao dito. O `#` não precisa: título e falas nunca começam uma linha.
- Testes: um que confere o arquivo gerado, outro para o escape.
- Marcar o item em `docs/PENDENCIAS.md` como feito, já sem o SRT.
