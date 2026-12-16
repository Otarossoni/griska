# Pendências

Ideias e melhorias para depois. Para adicionar uma, copie o modelo no fim do arquivo. Quando ficar pronta, marque com `[x]`.

## Integração com o sistema operacional

Hoje o app não tem nenhuma integração com elementos fora da própria janela.

- [ ] **Notificar quando a gravação parar por falta de espaço**
  - O quê: enviar uma notificação do sistema operacional quando o app parar e salvar a gravação porque o disco está quase cheio.
  - Por quê: durante a reunião, a janela do Griska costuma estar escondida. O aviso dentro do app pode passar despercebido.

## Gravação

- [ ] **Testar a gravação em um computador com Windows**
  - O quê: gravar, ouvir, desconectar um dispositivo e fechar o app durante uma gravação.
  - Por quê: o suporte foi programado, mas só o Linux foi testado.
- [ ] Pausar e retomar
- [ ] Cortar trechos do áudio
- [ ] Escolher a pasta onde as gravações são salvas
- [ ] Atalhos globais de teclado para iniciar e parar

## Instalação

- [ ] **Wizard de instalação**
  - O quê: instalar o app no Linux e no Windows já com tudo o que ele precisa, incluindo o modelo de transcrição.
  - Por quê: o app é distribuído como executável, e a pessoa não deve precisar instalar nem baixar nada depois.

## Transcrição (próxima etapa)

- [ ] Transcrever no próprio computador, com Whisper
- [ ] Tela da transcrição em formato de conversa, em que clicar numa fala leva o áudio àquele ponto
- [ ] Exportar para Markdown, TXT e SRT
- [ ] Opção em Configurações: manter a gravação na íntegra ou somente a transcrição
  - O padrão é manter a gravação. O áudio só é apagado depois que a transcrição for salva sem erro.
- [ ] Diferenciar os participantes remotos entre si (sem previsão)

## Modelo

```
- [ ] **Título curto**
  - O quê: o que deve acontecer.
  - Por quê: que problema resolve.
```
