# Plano 004: Converter as duas faixas para FLAC ao mesmo tempo

> **Para quem executa:** siga os passos em ordem e rode cada verificação antes de avançar. Se algo de "Pare e avise" acontecer, pare e relate, sem improvisar. No fim, atualize a linha deste plano em `plans/README.md`.
>
> **Antes de começar:** rode `git diff --stat c9d7f06 -- src-tauri/src/convert.rs src-tauri/src/commands.rs`. Mudanças dos planos anteriores são esperadas. Se houver outras, compare os trechos de "Como está hoje" com o código. Se não baterem, pare e avise.

- **Prioridade:** P2 · **Esforço:** P/M · **Risco:** Baixo
- **Categoria:** desempenho · **Escrito no commit:** `c9d7f06`, 2026-12-22

## Por que

Depois de parar, cada faixa é convertida e conferida, uma após a outra. Medido por faixa de 1 hora: 8,8 s para converter e 4,1 s para conferir, ou cerca de 26 s com as duas. A transcrição só começa depois. Em paralelo, o tempo cai para perto da metade.

## Como está hoje

`src-tauri/src/convert.rs`:

- `convert_recording(library, id, free_space: &dyn Fn(&Path) -> io::Result<u64>)` percorre `library.load(id)?.tracks`. Para cada `.wav`, chama `convert_track`, que devolve `Converted`, `Empty` ou `NoSpace`.
- Em `Converted`, atualiza `track.file` nos metadados com `update_with_retries` e **só depois** apaga o WAV. Essa ordem protege o áudio se o app cair e não pode mudar.
- `convert_track` exige espaço livre maior ou igual ao tamanho do WAV da faixa. Como uma faixa termina antes da outra, o espaço do primeiro WAV já foi devolvido quando a segunda começa.
- `convert_or_warn` repassa `free_space`. É chamada em `commands.rs`, na thread de conversão, com `&available_bytes`.

## Escopo

- **Pode mudar:** `src-tauri/src/convert.rs`. Em `commands.rs`, só o tipo do argumento, se o compilador exigir.
- **Não mexa em:** `encode`, `same_samples`, a conferência do FLAC, os textos de aviso e a fila, que continua com uma gravação por vez.

## Passos

### 1. Tipo que pode ir para outra thread
Troque o tipo de `free_space` em `convert_recording`, `convert_or_warn` e `convert_track` para `&(dyn Fn(&Path) -> io::Result<u64> + Sync)`.

**Verifique:** `cargo test convert` passa em `src-tauri`.

### 2. Separar a conversão do registro
Extraia para uma função o que acontece com o resultado de uma faixa: metadados, exclusão do WAV e aviso. Ainda em sequência.

**Verifique:** `cargo test convert` passa.

### 3. Converter em paralelo quando há espaço
- Some o tamanho dos WAV a converter. Se houver mais de um e `free_space` for maior ou igual à soma, chame `convert_track` de cada um com `std::thread::scope`.
- Senão, ou se não der para saber o espaço, use o caminho em sequência, que precisa de menos disco. **Registre cada faixa antes de converter a próxima.**
- No caminho em paralelo, espere todas e registre os resultados na thread original, na ordem das faixas.
- Se uma thread entrar em panic, repasse com `std::panic::resume_unwind`, para o comportamento continuar o de hoje.

**Verifique:** `cargo test convert` passa.

## Testes

Em `convert.rs`, com os auxiliares `recording`, `noise`, `read_flac` e `PLENTY`, que já existem:

1. Duas faixas com espaço de sobra: os dois FLAC têm as amostras certas, os WAV somem, e o estado fica `Ready` com `Flac`.
2. Espaço para uma faixa, mas não para a soma: as duas são convertidas, em sequência.
3. Uma faixa ilegível e outra boa: a boa vira FLAC, a outra fica em WAV com aviso, e o formato fica `Wav`.
4. Nenhum `.tmp` sobra na pasta.

## Pronto quando

- [ ] `cargo test` passa em `src-tauri`, com os testes novos. Rode 3 vezes, por causa das threads.
- [ ] `git status` só mostra arquivos do escopo e `plans/`.

## Pare e avise se

- Um teste existente usar uma função de espaço que não possa ser `Sync` sem mudar o que ele verifica.
- For preciso apagar um WAV antes de salvar os metadados.

## Manutenção

Em um HD mecânico, o ganho pode ser menor, porque as duas faixas disputam o disco. A conversão passa a usar até dois núcleos.

## Regras do repositório

- Trabalhe na branch `develop`. Não faça commit nem push sem o usuário pedir. Quando ele pedir, use Conventional Commits em inglês, como `feat: keep the key of each provider`.
- Comentários e nomes em inglês. Os comentários explicam o motivo, em frases curtas, como no código ao redor. Não apague os que já existem e continuam valendo.
- Nenhuma dependência nova: o projeto exige revisão de licenças para isso.
- Não rode um formatador no repositório inteiro.
