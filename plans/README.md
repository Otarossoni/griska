# Planos de desempenho

Vêm da análise de desempenho feita no commit `c9d7f06`, em 2026-12-22. Execute na ordem, um por vez. Depois de cada um, atualize a tabela.

| Plano | Título | Prioridade | Esforço | Depende de | Situação |
| --- | --- | --- | --- | --- | --- |
| [001](001-guardar-ondas.md) | Guardar as ondas das faixas em disco | P1 | P | — | PRONTO |
| [002](002-transcricao-sem-redesenho.md) | Redesenhar só a fala que mudou | P1 | P/M | — | PRONTO |
| [003](003-consulta-sem-redesenho.md) | Não redesenhar o app quando os dispositivos não mudam | P1 | P | — | PRONTO |
| [004](004-flac-em-paralelo.md) | Converter as duas faixas para FLAC ao mesmo tempo | P2 | P/M | — | PRONTO |
| [005](005-onda-durante-gravacao.md) | Calcular a onda durante a gravação | P2 | M | 001 | PRONTO |

Situações: A FAZER, EM ANDAMENTO, PRONTO, BLOQUEADO (com o motivo).

## Verificação

- Na raiz: `pnpm typecheck` e `pnpm test`.
- Em `src-tauri`: `cargo test`.

As medições usaram áudio sintético em um i5-14600K, com Linux.

## Adiado

- **Pular o silêncio dentro dos trechos da transcrição:** pode render muito, mas depende das reuniões e pode cortar palavras. Medir antes, com gravações reais e autorização do usuário.
- **Carregar a pílula sem o resto do app:** hoje as duas janelas leem o mesmo JS de 714 KB. O ganho não foi medido.

## Avaliado e descartado

- **Ajustar as threads do modelo:** o padrão já empata com o melhor resultado (0,45 s por trecho de 28 s, contra cerca de 0,54 s com 4 a 8 threads).
- **Transcrever as duas faixas ao mesmo tempo:** 11% mais rápido com 14 núcleos, 33% mais lento com 4, e cerca de 900 MB a mais de memória.
- **LTO:** sem ganho claro de velocidade no teste de áudio.
- **`panic = "abort"`:** quebraria a recuperação de falhas, que usa `catch_unwind`.
- **Manter o modelo na memória após o ditado:** ele carrega em 0,66 s, com os arquivos em cache, enquanto o app já escuta.
