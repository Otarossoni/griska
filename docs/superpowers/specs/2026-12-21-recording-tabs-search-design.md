# Tela da gravação: abas, busca e exportar

## Intenção

A tela da gravação junta o áudio e tudo o que se faz com a transcrição. Com a busca agora, e o resumo e outras exportações depois, ela fica cheia. O usuário quer reorganizar a tela, sem mudar a identidade visual, e buscar termos falados na transcrição, como um Ctrl+F.

## Objetivos

- Abaixo do player, duas abas: **Transcrição** e **Áudio**. Só aparecem quando a gravação tem transcrição. A aba aberta ao entrar é a Transcrição.
- **Áudio** recebe a lista de faixas (`TrackList`), sem mudanças nela.
- **Transcrição** ganha uma barra própria, com busca à esquerda e "Exportar ▾" à direita, acima das falas.
- **Busca:**
  - Ctrl+F na tela da gravação abre a aba Transcrição e foca o campo.
  - Ignora maiúsculas e acentos ("reuniao" acha "Reunião").
  - Destaca todas as ocorrências e marca a atual com uma cor mais forte. Mostra "2 de 7", ou "Nenhum resultado".
  - Enter vai para a próxima, Shift+Enter para a anterior, e os botões ↑ e ↓ fazem o mesmo. A navegação dá a volta.
  - Esc limpa o campo.
  - Pular para uma ocorrência rola a lista até ela, sem mexer no áudio. Para ouvir o trecho, clica-se na fala, como hoje.
- **Exportar ▾:** um menu com Markdown (`.md`) e Texto (`.txt`). Substitui o botão `.md` de agora. Os dois usam o diálogo "Salvar como" e os formatos que a exportação de gravações já gera.
- **Barra fina ao rolar:** quando o player sai de vista, aparece presa no topo uma barra com ▶/❚❚, a linha de progresso (clicável) e o tempo. Some ao voltar para cima. A barra de busca fica presa logo abaixo dela.

## Fora do escopo e anti-objetivos

- **Não mudar a identidade visual.** O player, a capa, o título, as faixas e as falas ficam como estão. A barra fina, as abas, a busca e o menu usam os mesmos tokens, botões e menus que o app já tem.
- Nenhum "em breve": nada de Resumo, Obsidian ou Notion na tela até existirem.
- Buscar em todas as gravações. A busca do topo continua filtrando a biblioteca pelo título.
- Separar o áudio e a transcrição em telas diferentes ou criar um player global.

## Abordagens

1. **Abas na mesma tela, com o player como está e uma barra fina ao rolar.** Escolhida. Organiza sem perder o clique na fala, que leva o áudio.
2. Duas colunas, áudio e transcrição lado a lado. Aperta em janela de notebook.
3. Telas separadas, com um mini-player global. É o mais caro, e o player teria de sair da tela.
4. Só arrumar a tela atual. Resolve a busca, mas a tela volta a apertar com o resumo.

O usuário viu um protótipo em HTML da abordagem 1 e aprovou a organização, mantendo o visual atual.

## Como fica

- `RecordingDetail.tsx`: cabeçalho, avisos e `Player` como hoje. Abaixo, as abas quando há transcrição. Sem transcrição, só o `TrackList`, como hoje.
- Abas: `@radix-ui/react-tabs`, se a licença for MIT, como os outros Radix. Do contrário, botões com `role="tab"`.
- Barra fina: um componente novo que recebe o mesmo `player`. Aparece por `IntersectionObserver` sobre o `Player`.
- Busca: o estado (termo, ocorrências, atual) num hook testável sem a tela. A comparação normaliza com `NFD` e tira as marcas (`\p{M}`). O destaque usa `<mark>`. As falas continuam clicáveis.
- Exportar: o comando `save_markdown` vira `save_transcript(id, format)`, com `format` `"markdown"` ou `"text"`. O texto reaproveita `as_text`.
- Textos novos nos 7 idiomas: abas, campo de busca, contagem, "Nenhum resultado", anterior e próxima, Exportar, Markdown e Texto.

## Decisões minhas, a conferir

- Abas só com transcrição. Sem ela, a tela fica como hoje.
- "Texto (.txt)" no menu, ao lado do Markdown, porque já existe o formato e custa pouco.
- Pular entre ocorrências não move o áudio.
- O Ctrl+F só vale na tela da gravação. Nas outras, não faz nada, como hoje.
