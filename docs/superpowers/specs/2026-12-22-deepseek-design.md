# DeepSeek como provedor dos resumos

## Intenção

Ter uma terceira opção de provedor, mais barata, na mesma janela e com a mesma lógica da OpenAI e do Claude.

Complementa `2026-12-22-resumo-ia-design.md` e `2026-12-22-claude-design.md`, que continuam valendo no que não é dito aqui.

## Fora do escopo

- Dois provedores conectados ao mesmo tempo.
- Mostrar preços no app ou escolher o horário mais barato.

## Abordagens

1. **Responses API da DeepSeek, com `ureq`.** Escolhida. Aceita `json_schema`, e não pede dependência nova.
2. Chat Completions. Só tem `json_object`, sem esquema, e a documentação avisa que a resposta pode vir vazia.
3. API compatível com a da Anthropic. Em `output_config`, só documenta `effort`.

## Comportamento

**Lista de modelos.** `GET https://api.deepseek.com/models`, na ordem da API. Saem os que declaram não escrever texto (`output_modalities`). A API não informa data de desligamento.

**Resumo.** `POST https://api.deepseek.com/responses`, com as mesmas instruções, o mesmo texto e o mesmo formato. `reasoning.effort` é `low`: o padrão, `high`, custa mais e pode passar do limite de 16 mil tokens, que inclui o raciocínio. Só vale uma resposta com `status: "completed"`. A documentação não promete seguir o esquema à risca, então a resposta é sempre conferida.

**Erros:**

| Causa | Resposta da API |
|---|---|
| Chave recusada | 401 |
| Sem saldo | 402 |
| Modelo desligado | 404 |
| Modelo que não serve, ou transcrição longa demais | 400 e 422 |
| Muitos pedidos ou API sobrecarregada | 429 e 503 |
| Recusa | 200, `incomplete` com `content_filter` |

O texto de um erro nunca é mostrado nem vai para o log.

**Aviso.** A DeepSeek trata e guarda dados na China, e a política dela permite usar o que é enviado para treinar os modelos. Nem a política nem os termos abrem exceção para a API. A janela diz isso antes de conectar.

## Testes

- **Rust e interface:** pedido, lista, resposta, erros, conexão, aviso e links, com respostas de exemplo.
- **À mão, com uma chave real:** conectar, resumir e trocar de provedor.

## Fontes

Consultadas em 22/12/2026: [Responses API](https://api-docs.deepseek.com/api/create-response), [modelos](https://api-docs.deepseek.com/api/list-models), [erros](https://api-docs.deepseek.com/quick_start/error_codes), [preços](https://api-docs.deepseek.com/quick_start/pricing), [privacidade](https://cdn.deepseek.com/policies/en-US/deepseek-privacy-policy.html) e [termos](https://cdn.deepseek.com/policies/en-US/deepseek-open-platform-terms-of-service.html).
