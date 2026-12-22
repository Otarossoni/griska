# Plano 005: Calcular a onda durante a gravação

> **Para quem executa:** siga os passos em ordem e rode cada verificação antes de avançar. Se algo de "Pare e avise" acontecer, pare e relate, sem improvisar. No fim, atualize a linha deste plano em `plans/README.md`.
>
> **Antes de começar:** rode `git diff --stat c9d7f06 -- src-tauri/src/recorder/track.rs src-tauri/src/recorder/session.rs src-tauri/src/library.rs`. Mudanças dos planos anteriores são esperadas. Se houver outras, compare os trechos de "Como está hoje" com o código. Se não baterem, pare e avise.

- **Prioridade:** P2 · **Esforço:** M · **Risco:** Médio
- **Categoria:** desempenho · **Escrito no commit:** `c9d7f06`, 2026-12-22

**Depende de:** plano 001 concluído.

## Por que

Parar uma gravação relê todos os WAV para calcular a onda, enquanto a pessoa espera. Medido: 1,8 s por faixa de 1 hora, ou cerca de 3,7 s com duas e 45 s em 12 horas, o limite do app. As amostras já passam pelo `TrackWriter`, então os picos podem ser guardados na hora. Eles também servem para o `waveforms.json` do plano 001, e a primeira abertura fica rápida.

## Como está hoje

`src-tauri/src/recorder/track.rs`:

- Todo áudio passa por `write_resampled`, que grava com `self.wav.write(&self.samples)`. Lacunas passam por `self.wav.write_silence`. `self.wav.frames()` é a posição atual.
- `finish(mut self, total: Duration) -> io::Result<()>` grava o resto e deixa o arquivo com exatamente `to_frames(total)` amostras: completa com silêncio ou corta.
- `waveform(paths, bars)` relê os WAV, junta as faixas pelo maior pico de cada barra e divide tudo pelo maior valor (ou por 1, em silêncio total). `recovery.rs` também a usa.

`src-tauri/src/recorder/session.rs`, em `Session::finish`: finaliza cada faixa, junta os caminhos e chama `let waveform = waveform(&paths, WAVEFORM_BARS)?;`. `WAVEFORM_BARS` é 34.

Do plano 001, em `library.rs`: `TrackPeaks { kind, frames, peaks }`, com picos de 0 a 1 **não normalizados** (`amostra.abs() / 32768`), e `Library::save_waveforms`.

## Escopo

- **Pode mudar:** `src-tauri/src/recorder/track.rs` e `src-tauri/src/recorder/session.rs`.
- **Não mexa em:** `wav.rs`, `recovery.rs`, `capture.rs`, sincronia com o relógio e a função `waveform`, usada na recuperação e nas gravações curtas.

## Passos

### 1. Acumular os picos
Em `track.rs`, crie um acumulador com um `Vec<u16>`: o maior `unsigned_abs()` de cada bloco de 4.800 amostras (100 ms). Doze horas ocupam menos de 1 MB. Em `write_resampled`, antes de gravar, some as amostras a partir da posição `self.wav.frames()`. O silêncio não precisa de nada: um bloco ausente vale 0.

### 2. Devolver os picos ao terminar
`TrackWriter::finish` passa a devolver `io::Result<Peaks>`, com os blocos e o total de amostras do arquivo. Blocos além do total são ignorados. Crie um método que resuma em `bars` barras: o bloco que começa na amostra `s` vai para a barra `s * bars / total`, limitada a `bars - 1`.

### 3. Usar em `Session::finish`
- **Menos de 60 segundos:** continue com `waveform(&paths, ...)`. Reler é instantâneo, e blocos de 100 ms seriam grosseiros.
- **60 segundos ou mais:** monte a onda com os picos em memória, com a mesma junção e a mesma normalização de `waveform`. Extraia essa conta para uma função comum, em vez de copiá-la. Depois de atualizar os metadados, chame `save_waveforms` com os picos por faixa. Falha ao salvar só gera `eprintln!` e **nunca** impede de concluir a gravação.

**Verifique cada passo:** `cargo test recorder` passa em `src-tauri`.

## Testes

1. Em `track.rs`: 61 s com um trecho alto em posição conhecida. O resumo em 34 barras bate com `waveform` do arquivo, exceto nas barras vizinhas da fronteira do trecho, por causa dos blocos de 100 ms.
2. Uma lacuna no meio vira silêncio no lugar certo.
3. `finish` com `total` menor que o gravado ignora o que foi cortado; com `total` maior, completa com 0.
4. Em `session.rs`: sessão de mais de 60 s com duas faixas. `metadata.waveform` tem 34 valores, com máximo 1,0, e `waveforms.json` tem as duas faixas com o `frames` do WAV.
5. Sessão curta: o resultado é o mesmo de hoje. Os testes atuais já cobrem.

Os testes enviam amostras prontas, sem esperar o tempo real.

## Pronto quando

- [ ] `cargo test` passa em `src-tauri`, com os testes novos.
- [ ] Nenhuma expectativa dos testes antigos do gravador mudou.
- [ ] `git status` só mostra arquivos do escopo e `plans/`.
- [ ] O usuário foi avisado de que falta gravar mais de 1 minuto no app real e conferir a onda, com pausa e com uma fonte desligada.

## Pare e avise se

- O plano 001 não estiver pronto, ou `TrackPeaks` for diferente do descrito.
- For preciso mexer em `wav.rs` ou na sincronia para os testes passarem.
- O áudio gravado mudar em qualquer teste.

## Manutenção

Este é o caminho mais sensível do app: um erro aqui pode custar uma gravação. Na revisão, confira que nenhum erro novo sai de `Session::finish` por causa da onda.

## Regras do repositório

- Trabalhe na branch `develop`. Não faça commit nem push sem o usuário pedir. Quando ele pedir, use Conventional Commits em inglês, como `feat: keep the key of each provider`.
- Comentários e nomes em inglês. Os comentários explicam o motivo, em frases curtas, como no código ao redor. Não apague os que já existem e continuam valendo.
- Nenhuma dependência nova: o projeto exige revisão de licenças para isso.
- Não rode um formatador no repositório inteiro.
