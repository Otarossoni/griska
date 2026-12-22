# Plano 003: Não redesenhar o app quando os dispositivos não mudam

> **Para quem executa:** siga os passos em ordem e rode cada verificação antes de avançar. Se algo de "Pare e avise" acontecer, pare e relate, sem improvisar. No fim, atualize a linha deste plano em `plans/README.md`.
>
> **Antes de começar:** rode `git diff --stat c9d7f06 -- src/lib/use-polled-command.ts`. Mudanças dos planos anteriores são esperadas. Se houver outras, compare os trechos de "Como está hoje" com o código. Se não baterem, pare e avise.

- **Prioridade:** P1 · **Esforço:** P · **Risco:** Baixo
- **Categoria:** desempenho · **Escrito no commit:** `c9d7f06`, 2026-12-22

## Por que

`useAudioSources`, usado em `App.tsx`, pede a lista de dispositivos a cada 5 segundos. Cada resposta é um objeto novo, e o React redesenha o app inteiro mesmo com a lista igual, em qualquer tela, inclusive a biblioteca com todos os cards.

## Como está hoje

`src/lib/use-polled-command.ts`, dentro de `refresh`:

```ts
const next = await invoke<T>(command);
if (isActive) setResult(next);
```

É usado por `src/lib/use-audio-sources.ts` (5 s) e `src/lib/use-disk-usage.ts` (30 s). As respostas são JSON pequeno vindo do Rust, com os campos sempre na mesma ordem.

## Escopo

- **Pode mudar:** `src/lib/use-polled-command.ts` e `src/lib/use-polled-command.test.tsx` (criar).
- **Não mexa em:** intervalos e quem usa o hook. Não pause a consulta com a janela escondida: a bandeja e a pílula iniciam gravações com os dispositivos que essa janela conhece.

## Passos

### 1. Manter o objeto anterior
Troque o `setResult(next)` por uma atualização com função que devolva o valor anterior quando `JSON.stringify` dos dois for igual. Explique o motivo em um comentário curto. `null` e `undefined` continuam diferentes: `undefined` é carregando, e `null` é falha.

**Verifique:** `pnpm typecheck` passa.

## Testes

Crie `src/lib/use-polled-command.test.tsx`, no estilo de `src/lib/use-player.test.tsx` (simulação de `invoke` e `isTauri`, `createRoot` e `act`). Use `vi.useFakeTimers()`:

1. Duas respostas iguais em objetos diferentes mantêm a mesma referência.
2. Uma resposta diferente atualiza o resultado.
3. Uma falha vira `null`, e uma resposta igual à de antes da falha volta a aparecer.

## Pronto quando

- [ ] `pnpm typecheck` e `pnpm test` passam, com os testes novos.
- [ ] `git status` só mostra arquivos do escopo e `plans/`.

## Pare e avise se

- Algum componente depender de receber um objeto novo a cada consulta.

## Manutenção

A comparação serve para respostas pequenas. Para uma resposta grande, use um evento do Rust em vez de consulta periódica.

## Regras do repositório

- Trabalhe na branch `develop`. Não faça commit nem push sem o usuário pedir. Quando ele pedir, use Conventional Commits em inglês, como `feat: keep the key of each provider`.
- Comentários e nomes em inglês. Os comentários explicam o motivo, em frases curtas, como no código ao redor. Não apague os que já existem e continuam valendo.
- Nenhuma dependência nova: o projeto exige revisão de licenças para isso.
- Não rode um formatador no repositório inteiro.
