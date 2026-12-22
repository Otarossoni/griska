# Plano 002: Redesenhar só a fala que mudou

> **Para quem executa:** siga os passos em ordem e rode cada verificação antes de avançar. Se algo de "Pare e avise" acontecer, pare e relate, sem improvisar. No fim, atualize a linha deste plano em `plans/README.md`.
>
> **Antes de começar:** rode `git diff --stat c9d7f06 -- src/features/recordings/components/TranscriptView.tsx src/features/recordings/components/TranscriptView.test.tsx`. Mudanças dos planos anteriores são esperadas. Se houver outras, compare os trechos de "Como está hoje" com o código. Se não baterem, pare e avise.

- **Prioridade:** P1 · **Esforço:** P/M · **Risco:** Baixo
- **Categoria:** desempenho · **Escrito no commit:** `c9d7f06`, 2026-12-22

## Por que

Ao tocar, o Rust envia a posição 10 vezes por segundo. `RecordingDetail` guarda esse estado e redesenha tudo, inclusive todas as falas. Medido só no React, em um i5-14600K: 2,2 ms por evento com 1.000 falas e 7,9 ms com 3.000. Um notebook básico será bem mais lento. Só a fala atual precisa mudar.

## Como está hoje

`src/features/recordings/components/TranscriptView.tsx`:

- Calcula `playing`, o índice da fala atual, com `lines.filter(...).length - 1`. Isso é rápido e pode ficar.
- Desenha as falas em `lines.map(...)`, direto no componente, sem `memo`. Cada linha tem um `div` com `onClick`, um `button` com o horário, o nome de quem fala e `highlight(text, index, hits, currentHit)`.
- `highlight` percorre todos os resultados da busca em cada linha.
- `player.playFrom` vem de `usePlayer` e é uma função nova a cada render. Passada a um componente com `memo`, anularia o ganho.
- `src/components/ui/Waveform.tsx` é o modelo de `memo` no projeto, com um comentário que diz o motivo.

## Escopo

- **Pode mudar:** `TranscriptView.tsx` e `TranscriptView.test.tsx`.
- **Não mexa em:** `use-player.ts`, `RecordingDetail.tsx`, aparência, textos, atributos `aria-*`, `data-hit` e a rolagem até o resultado da busca. Não adicione virtualização: ela quebraria a seleção de texto entre falas.

## Passos

### 1. Função estável
Em `TranscriptView`, guarde o `playFrom` mais recente em um `ref`, atualizado em um `useEffect` sem dependências, como em `src/lib/use-tauri-event.ts`. Crie `handleClick` com `useCallback` e dependências vazias, lendo do `ref`. Mantenha a lógica atual de botão e de seleção de texto.

### 2. Resultados por linha
Com `useMemo` em `[hits]`, monte um `Map<number, { hit: Hit; index: number }[]>` por `hit.line`. `highlight` passa a receber só os da linha, mantendo o `index` global, usado em `data-hit`.

### 3. Lista e linha com `memo`
- `TranscriptRow = memo(...)`: recebe `line`, `isPlaying`, `isLocked`, `hits` (ou `undefined`), `currentHit`, `texts` e `onPlay(event, start)`. Passe `currentHit` só para a linha que o contém e `-1` para as outras.
- `TranscriptLines = memo(...)`: recebe `lines`, `playing`, `isLocked`, o `Map`, `currentHit`, `texts` e `onPlay`, e desenha as linhas. Assim, um evento que não troca a fala não percorre a lista.
- `texts` vem de `useI18n()` em `TranscriptView` e só muda com o idioma. Não chame `useI18n` em cada linha.

O HTML final deve ser idêntico ao atual.

**Verifique cada passo:** `pnpm typecheck` e `pnpm test src/features/recordings` passam.

## Testes

Em `TranscriptView.test.tsx`, reaproveite `show` e as falas do arquivo:

1. Conte os desenhos das linhas com `vi.mock("@/lib/format-duration")`, que chama a função real e registra as chamadas. De `show(3)` para `show(3.1)`, nenhuma chamada nova, mesmo com um `playFrom` novo a cada render.
2. De `show(3)` para `show(66)`, a fala atual muda.
3. Se `playFrom` for trocado sem mudar a fala, o clique chama o mais novo.
4. Um resultado de busca muda só a linha dele, com o `data-hit` certo.

## Pronto quando

- [ ] `pnpm typecheck` e `pnpm test` passam, com os testes novos.
- [ ] Os testes antigos de `TranscriptView` e `RecordingDetail` passam sem alteração nas expectativas.
- [ ] `git status` só mostra arquivos do escopo e `plans/`.

## Pare e avise se

- For preciso mudar `usePlayer` ou `RecordingDetail` para o teste 1 passar.
- Algum teste antigo só passar com a expectativa alterada.

## Manutenção

Toda propriedade nova de `TranscriptRow` precisa ser estável entre renders, ou o ganho some sem nenhum erro. O teste 1 protege isso.

## Regras do repositório

- Trabalhe na branch `develop`. Não faça commit nem push sem o usuário pedir. Quando ele pedir, use Conventional Commits em inglês, como `feat: keep the key of each provider`.
- Comentários e nomes em inglês. Os comentários explicam o motivo, em frases curtas, como no código ao redor. Não apague os que já existem e continuam valendo.
- Nenhuma dependência nova: o projeto exige revisão de licenças para isso.
- Não rode um formatador no repositório inteiro.
