# Enviar transcrições para o Obsidian

## Intenção

Usar o Obsidian como registro das reuniões: cada transcrição vira uma nota no vault, para consultar e catalogar depois. O que importa é não faltar nenhuma reunião e ser fácil encontrar cada uma.

## Objetivos

- Conectar um vault em Configurações › Integrações.
- Quando uma transcrição termina, criar a nota sem a pessoa precisar fazer nada. Dá para desligar.
- Enviar ou reenviar uma gravação pela tela dela, e abrir a nota no Obsidian.

## Fora do escopo

- Manter a nota sincronizada: renomear ou excluir a gravação não muda a nota.
- Ler o que a pessoa escreve no vault.
- Copiar o áudio para o vault.
- Enviar várias gravações antigas de uma vez. Cada uma pode ser enviada pela tela dela.
- Resumo e ditados.

## O que não pode acontecer

- Criar notas soltas na raiz do vault, que encheria rápido.
- Apagar ou substituir uma nota sem a pessoa confirmar.
- Uma falha no envio atrapalhar a gravação ou a transcrição.
- Uma reunião ficar fora do vault sem a pessoa saber.

## Abordagens

1. **Enviar uma vez, automaticamente, com botão para as antigas e os reenvios.** Escolhida pelo usuário. O registro fica completo, e o app não disputa a nota com a pessoa. Em troca, a nota não acompanha mudanças feitas depois.
2. Manter sincronizado. Recusada: exige detectar edições, notas movidas e conflitos, com risco de apagar o que a pessoa escreveu.
3. Só pelo botão. Recusada: depende de lembrar, e o registro fica com buracos.

Um plugin do Obsidian seria outro projeto para instalar e manter. Enviar o texto por `obsidian://` pode estourar o limite do link. O Griska grava o arquivo direto na pasta do vault, e isso funciona com o Obsidian fechado.

## A nota

Em `<vault>/Griska/2026-12-22 Reunião de pauta.md`:

```markdown
---
title: "Reunião de pauta"
date: 2026-12-22T14:30:00
duration: "42:10"
tags:
  - griska
griska_id: "<id da gravação>"
---

## Transcrição

**[0:03] Você:** Bom dia, vamos começar pela pauta.

**[0:08] Participantes:** Pode ser.
```

- **Propriedades:** os nomes são fixos, em inglês, para que os filtros continuem valendo se o idioma do app mudar. Os textos do corpo seguem o idioma do app.
- **Título:** `title` guarda o nome original, porque o nome do arquivo perde alguns caracteres. O valor é escrito como texto YAML entre aspas, com escape.
- **Data:** hora local da gravação, sem fuso, no formato que o Obsidian reconhece.
- **Nome do arquivo:** reaproveita `folder_name`, e troca também `#`, `^`, `[` e `]` por `-`, que quebram links do Obsidian. Se o nome já existir, usa `(2)`, `(3)` e assim por diante.
- **Data repetida:** uma gravação com o nome padrão perde a data dele no nome do arquivo, porque ela já está na frente: `2026-12-22 Gravação 14-30.md`.
- **Corpo:** além do que `escape_markdown` já escapa, escapa `$`, `%` e `=`, que o Obsidian usa para fórmulas, comentários e destaques.
- **Sem falas:** a nota é criada mesmo assim, com `no_speech`. A reunião aconteceu, e o registro mostra isso.

### Modelo da pessoa

Pedido pelo usuário depois do primeiro teste. A pessoa escolhe um arquivo `.md`, de dentro ou de fora do vault, e a nota segue esse arquivo. O Griska não procura modelos sozinho e nunca altera o arquivo, que é lido a cada envio.

- **Variáveis:** `{{date}}` e `{{transcript}}` são as que a tela ensina. O título não precisa de uma: é o nome do arquivo, que já leva o nome da gravação. `{{title}}` e `{{time}}` também são preenchidas, porque são do Obsidian, e ele só preenche o que insere por conta própria. Só as que estiverem no arquivo são preenchidas, e as desconhecidas ficam como estão. A data e a hora são as da gravação.
- **Formatos:** `{{date:DD/MM/YYYY}}` e `{{time:HH:mm}}` usam os do Moment.js, como no Obsidian. Sem formato, vale o que a pessoa configurou nos modelos do Obsidian.
- **Sem `{{transcript}}`:** a transcrição vai para o fim, com um título.
- **Propriedades:** as do modelo são mantidas. O app só acrescenta `griska_id`, sem o qual não reconheceria a nota.
- **Modelo que sumiu:** a nota sai no formato padrão, com um aviso, para nenhuma reunião ficar de fora.
- **Fora do escopo:** scripts do plugin Templater, que só rodam dentro do Obsidian.

## Telas

Configurações › Integrações, sem conexão:

```
Obsidian                                        [ Conectar ]
Salve as transcrições como notas no seu vault.
```

Conectado:

```
Vault                                 [ Trocar ] [ Desconectar ]
/home/ana/Notas

Pasta das notas                                   [ Escolher ]
Griska

Enviar automaticamente                                   (●  )
Cria a nota quando a transcrição termina.
```

- "Conectar" e "Trocar" abrem uma janela com os vaults encontrados, cada um com o nome e o caminho, e "Escolher outra pasta" no fim. Se nenhum for encontrado, a janela diz isso e mantém essa opção.
- As explicações ficam em um ícone de ajuda ao lado do nome do ajuste, como no nome padrão das gravações, para não poluir a tela. Valem para as tags do modelo e para a nuvem, que também aparece na janela de escolha do vault.
- Uma ajuda avisa que, se o vault for sincronizado com a nuvem, as transcrições também serão.
- O vault e a pasta das notas são escolhas separadas. O vault diz onde procurar, e as notas vão sempre para uma pasta dentro dele: `Griska`, ou outra que a pessoa escolher, como `Trabalho/Reuniões`.
- Desconectar não apaga nenhuma nota.

Na tela da gravação, só com um vault conectado, ao lado de "Exportar":

- **Ainda não enviada:** botão "Enviar ao Obsidian".
- **Enviada:** botão "Abrir no Obsidian". "Reenviar ao Obsidian" fica no menu Exportar.

## Comportamento

**Envio automático.** Ao terminar uma transcrição, com vault conectado e a opção ligada, a gravação é marcada como pendente e a nota é criada. Uma gravação já enviada a esse vault não é enviada de novo sozinha.

**Falhas.** Se o vault não estiver acessível, por exemplo em um disco desconectado, o app avisa e mantém a gravação pendente. Tenta de novo ao abrir e depois do próximo envio que der certo. O app nunca recria a pasta do vault: se ela sumiu, é falha. Já a pasta das notas dentro dele é criada quando falta.

**Reenvio.** Se a nota enviada ainda existir, o app pergunta antes de substituir e avisa que as edições feitas nela serão perdidas. Se a gravação mudou de nome, a nota também muda, e o aviso diz que links para o nome antigo podem deixar de funcionar. Se a nota foi movida ou apagada, ou se o arquivo no lugar dela tem outro `griska_id`, o app cria uma nota nova e não toca no que está lá.

**Abrir.** Usa `obsidian://open?path=<caminho codificado>`. Se a nota não estiver mais lá, avisa e oferece o reenvio.

## Como fica no código

- **`src-tauri/src/obsidian.rs` (novo):** encontra os vaults, monta a nota e a grava. Não depende do Tauri, para ser testado com pastas temporárias. A gravação usa um arquivo temporário oculto na mesma pasta e depois o renomeia, para o Obsidian nunca ver uma nota pela metade. Uma trava impede dois envios ao mesmo tempo.
- **`export.rs`:** expõe o que for comum, como nome seguro, falas e duração. A exportação atual não muda.
- **`settings.rs`:** `obsidian_vault: Option<PathBuf>`, `obsidian_folder: String` (`Griska`) e `obsidian_auto: bool` (ligado).
- **`library.rs`:** `Metadata` ganha um campo opcional com o estado do envio: pendente, ou enviado, com o vault e o caminho relativo da nota. Ausente nas gravações atuais. `adopt` limpa o campo ao importar um backup, porque o caminho é de outro computador.
- **`transcription/mod.rs`:** `TranscriptionObserver` ganha o aviso de transcrição concluída. O envio roda em outra thread, para um disco lento não travar a fila.
- **`commands.rs`:** comandos para listar e escolher o vault, escolher a pasta, enviar e abrir. Enviar sem confirmação responde que a nota já existe, e a interface então pergunta. A pasta das notas precisa ficar dentro do vault e não pode ser a raiz dele.
- **Interface:** `IntegrationSettings.tsx` no lugar de `UnderConstruction`, os botões em `TranscriptToolbar`, e textos nos 7 idiomas.
- **Dependências:** nenhuma nova.

### Onde o Obsidian lista os vaults

O arquivo `obsidian.json` fica em:

| Sistema | Pasta |
|---|---|
| Linux | `~/.config/obsidian` |
| Linux, Flatpak | `~/.var/app/md.obsidian/config/obsidian` |
| Linux, Snap | `~/snap/obsidian/current/.config/obsidian` |
| Windows | `%APPDATA%\obsidian` |
| macOS | `~/Library/Application Support/obsidian` |

Só entram na lista as pastas que existem e contêm `.obsidian`. A pasta escolhida à mão também precisa conter `.obsidian`. O formato não é documentado: se a leitura falhar, resta a escolha manual, sem erro na tela.

## Testes

- **Rust:** formato da nota, títulos com aspas e caracteres especiais, nomes repetidos, reenvio com e sem confirmação, nota movida ou de outra gravação, vault ausente, pendências, importação de backup e `obsidian.json` ausente ou inválido.
- **Interface:** conectar, desconectar, enviar, confirmar a substituição e abrir.
- **À mão:** no Linux, com o Obsidian instalado, conferir as propriedades e o link. Windows e macOS entram em `docs/PENDENCIAS.md`, porque não dá para testar aqui.

## Decisões minhas, a conferir

- O envio automático vem ligado ao conectar um vault.
- A propriedade `title`, que não estava no exemplo da conversa.
- A nota muda de nome no reenvio, se a gravação tiver mudado.
- Reuniões sem falas também geram nota.
- As gravações antigas são enviadas uma a uma.
