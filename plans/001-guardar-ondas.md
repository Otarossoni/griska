# Plano 001: Guardar as ondas das faixas em disco

> **Para quem executa:** siga os passos em ordem e rode cada verificação antes de avançar. Se algo de "Pare e avise" acontecer, pare e relate, sem improvisar. No fim, atualize a linha deste plano em `plans/README.md`.
>
> **Antes de começar:** rode `git diff --stat c9d7f06 -- src-tauri/src/library.rs src-tauri/src/commands.rs src-tauri/src/player.rs`. Mudanças dos planos anteriores são esperadas. Se houver outras, compare os trechos de "Como está hoje" com o código. Se não baterem, pare e avise.

- **Prioridade:** P1 · **Esforço:** P · **Risco:** Baixo
- **Categoria:** desempenho · **Escrito no commit:** `c9d7f06`, 2026-12-22

## Por que

Abrir uma gravação chama `get_waveforms`, que decodifica o áudio inteiro das duas faixas para tirar 34 picos de cada. Medido: 3,2 s de CPU por faixa de 1 hora (cerca de 6,4 s com as duas), em toda abertura. O áudio final não muda, então basta calcular uma vez e guardar.

## Como está hoje

- `src-tauri/src/commands.rs`, `get_waveforms`: carrega os metadados e, para cada faixa, faz `TrackReader::open(&dir.join(&track.file))?.peaks(WAVEFORM_BARS)?`. Devolve `Vec<(TrackKind, Vec<f32>)>`. `WAVEFORM_BARS` é 34 e fica em `recovery.rs`.
- `src-tauri/src/player.rs`, `TrackReader`: tem o campo privado `length: u64`, em amostras, lido só do cabeçalho ao abrir. É barato e é igual no WAV e no FLAC da mesma faixa, porque a conversão não perde nada.
- `src-tauri/src/library.rs`: arquivos por gravação em constantes (`METADATA_FILE`, `TRANSCRIPT_FILE`, `SUMMARY_FILE`). Modelo a seguir para gravar e ler:

```rust
pub fn save_summary(&self, id: &str, summary: &Summary) -> Result<(), LibraryError> {
    let _guard = self.lock();
    self.load(id)?;
    json_file::write(&self.dir(id)?.join(SUMMARY_FILE), summary)?;
    Ok(())
}
```

- `library.rs`, `audio_size`: soma tudo na pasta, menos `METADATA_FILE` e `TRANSCRIPT_FILE`. O comentário diz "everything but the JSON files", mas `summary.json` entra na conta. O arquivo novo também entraria.

## Escopo

- **Pode mudar:** `library.rs`, `commands.rs` e `player.rs`, em `src-tauri/src/`.
- **Não mexa em:** formato de `metadata.json`, resposta de `get_waveforms`, interface, `backup.rs` e `export.rs`. O arquivo novo é derivado do áudio: fora do backup, é recalculado na primeira abertura.

## Passos

### 1. Tamanho da faixa
Em `TrackReader`, adicione `pub fn length(&self) -> u64`.

### 2. Arquivo das ondas
Em `library.rs`, crie `const WAVEFORMS_FILE: &str = "waveforms.json";` e:

```rust
/// Amplitudes of a track, kept because finding them means reading all its audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackPeaks {
    pub kind: TrackKind,
    /// Length of the track. Another length means another audio. The same in WAV and in FLAC.
    pub frames: u64,
    /// From 0 to 1, not normalized.
    pub peaks: Vec<f32>,
}
```

Adicione `save_waveforms(&self, id, &[TrackPeaks]) -> Result<(), LibraryError>`, igual a `save_summary`, com a trava e o `load`. `json_file::write` cria a pasta que falta; sem essa checagem dentro da trava, uma gravação excluída voltaria. Adicione `load_waveforms(&self, id) -> Vec<TrackPeaks>`, que devolve uma lista vazia se o arquivo faltar ou estiver danificado, como `load_summary`.

### 3. Tamanho exibido
Em `audio_size`, ignore todo arquivo com extensão `json`.

### 4. Usar o arquivo
Em `get_waveforms`, abra cada `TrackReader` (isso mantém o erro para áudio ilegível). Use os picos guardados se `kind`, `frames` e `peaks.len() == WAVEFORM_BARS` baterem. Senão, calcule. Se algo foi calculado, salve a lista completa com `save_waveforms`. Falha ao salvar só gera `eprintln!`: a pessoa ainda vê as ondas. Ponha a lógica em uma função que receba `&Library` e `id`, para testar sem o Tauri.

**Verifique cada passo:** em `src-tauri`, `cargo check` termina sem erros nem avisos novos.

## Testes

Em `library.rs` ou `commands.rs`, no estilo dos testes de `library.rs` (`tempfile::tempdir`):

1. A segunda leitura usa o arquivo: salve picos diferentes dos reais com o `frames` certo e confira que são eles que voltam.
2. `frames` diferente faz recalcular e substitui o arquivo.
3. `waveforms.json` inválido faz recalcular.
4. `save_waveforms` em uma gravação excluída devolve erro e não recria a pasta.
5. `size_bytes` não conta `waveforms.json` nem `summary.json`.

## Pronto quando

- [ ] `cargo test` passa em `src-tauri`, com os testes novos.
- [ ] `pnpm typecheck` e `pnpm test` passam na raiz.
- [ ] `git status` só mostra arquivos do escopo e `plans/`.

## Pare e avise se

- `frames` do WAV e do FLAC da mesma faixa forem diferentes.
- Algum teste existente exigir uma lista exata de arquivos na pasta da gravação.

## Manutenção

O plano 005 grava este mesmo arquivo ao parar a gravação. Quem criar edição de áudio (cortar, por exemplo) deve apagar `waveforms.json`.

## Regras do repositório

- Trabalhe na branch `develop`. Não faça commit nem push sem o usuário pedir. Quando ele pedir, use Conventional Commits em inglês, como `feat: keep the key of each provider`.
- Comentários e nomes em inglês. Os comentários explicam o motivo, em frases curtas, como no código ao redor. Não apague os que já existem e continuam valendo.
- Nenhuma dependência nova: o projeto exige revisão de licenças para isso.
- Não rode um formatador no repositório inteiro.
