# OpenRouter como provedor dos resumos

## Intenção

Com uma só chave, dar acesso a modelos de muitas empresas, para cada pessoa escolher pelo preço ou pela qualidade. É o quarto provedor, na mesma janela dos outros.

Complementa `2026-12-22-resumo-ia-design.md`, `2026-12-22-claude-design.md` e `2026-12-22-deepseek-design.md`, que continuam valendo no que não é dito aqui.

## Fora do escopo

- Escolher a empresa que roda o modelo, ou mostrar preços no app.
- Liberar empresas que coletam dados.
- Entrar com a conta em vez de uma chave.

## Abordagens

1. **Módulo próprio, com Chat Completions e `ureq`.** Escolhida. Sem dependência nova.
2. Reaproveitar o código da OpenAI com outro endereço. A lista, os erros e a privacidade são diferentes.
3. Lista curta de modelos, mantida no app. Envelhece rápido e tira a vantagem do OpenRouter.

## Comportamento

**Lista de modelos.** `GET https://openrouter.ai/api/v1/models/user`, que exige a chave (`/models` é pública e aceitaria qualquer uma). Ficam os que só escrevem texto, aceitam `structured_outputs` e atendem em `/api/v1/chat/completions`, o que tira as variantes `:batch`. Os mais novos vêm primeiro. A data de `expiration_date` aparece quando é futura.

**Resumo.** `POST https://openrouter.ai/api/v1/chat/completions`, com as mesmas instruções, o mesmo texto e o mesmo formato, `reasoning.effort: "low"` e, sempre, `provider.data_collection: "deny"`: só atendem empresas que não coletam dados. Não vai nenhum cabeçalho que identifique o app. Só vale uma resposta com `finish_reason: "stop"`.

**Erros.** Podem vir também com status 200, no corpo ou em `choices[0]`. Nesse caso vale o `code` do erro.

| Causa | Resposta da API |
|---|---|
| Chave recusada | 401, ou 403 ao listar |
| Sem crédito | 402, menos o caso abaixo |
| Muitos pedidos ou sobrecarga | 429; 503 com `provider_overloaded`; 402 com `openrouter_in_flight_budget` |
| Ninguém oferece o modelo sem coletar dados | 404 e os outros 503 |
| Modelo que não serve, bloqueio, ou transcrição longa demais | 400 e 403 |
| Recusa | 200, com `content_filter` ou `refusal` |

O texto de um erro nunca é mostrado nem vai para o log.

**Menu de modelos.** Com mais de 12 modelos, de qualquer provedor, um campo de busca aparece no topo. Cada palavra digitada precisa estar no nome. Enter escolhe o primeiro, e as setas passam do campo para a lista e voltam. Passar o mouse não tira o foco do campo.

**Aviso.** O OpenRouter repassa o texto a quem roda o modelo. O app só usa empresas que não coletam dados, então alguns modelos podem não funcionar. Há uma taxa na compra de créditos: 5,5% no cartão, com mínimo de US$ 0,80.

## Testes

- **Rust e interface:** pedido, lista, resposta, erros, conexão, aviso, links e busca, com respostas de exemplo.
- **À mão, com uma chave real:** conectar, resumir com modelos de empresas diferentes e trocar de provedor.

## Fontes

Consultadas em 22/12/2026: [formato da resposta](https://openrouter.ai/docs/features/structured-outputs), [escolha de empresas](https://openrouter.ai/docs/features/provider-routing), [erros](https://openrouter.ai/docs/api-reference/errors), [raciocínio](https://openrouter.ai/docs/use-cases/reasoning-tokens), [variantes](https://openrouter.ai/docs/guides/routing/model-variants/overview.md) e [taxas](https://openrouter.ai/docs/faq).
