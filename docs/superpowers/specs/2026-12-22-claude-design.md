# Claude como provedor dos resumos

## Intenção

Cada pessoa usa a conta de IA que já tem. Hoje só há a OpenAI. O Claude, da Anthropic, entra na mesma janela e com a mesma lógica: escolher o provedor, colar a chave da API, escolher um modelo da lista e seguir.

Complementa `2026-12-22-resumo-ia-design.md`, que continua valendo no que não é dito aqui.

## Fora do escopo

- Entrar com a conta do claude.ai em vez de uma chave.
- Dois provedores conectados ao mesmo tempo.
- Trocar de modelo sozinho quando o Claude recusa um resumo (`fallbacks` da API). O app nunca escolhe um modelo pela pessoa.

## Abordagens

1. **HTTP com `ureq`, como na OpenAI.** Escolhida. Sem dependência nova.
2. SDK oficial em Rust (`anthropic`). Exige Rust 1.94.1 e código assíncrono. O projeto usa Rust 1.90 e código síncrono.
3. Camada compatível com a OpenAI. Descartada: esconde os recursos próprios da API, como a lista de capacidades.

## Comportamento

**Lista de modelos.** `GET /v1/models?limit=1000`, na ordem da API, que já traz os mais novos primeiro. Saem os que declaram não aceitar o formato de resposta (`capabilities.structured_outputs`). A data de `retires_at` aparece quando é futura.

**Resumo.** `POST /v1/messages`, com as mesmas instruções, o mesmo texto e o mesmo formato JSON da OpenAI. Só uma resposta com `stop_reason: "end_turn"` vale. No formato, o título de cada seção vem antes do conteúdo: com os tópicos primeiro, o `claude-opus-5-5` às vezes deixava a seção vazia, e uma decisão se perdia.

**Erros:**

| Causa | Resposta da API |
|---|---|
| Chave recusada ou sem permissão | 401, ou 403 com `permission_error` |
| País sem suporte | 403, demais tipos |
| Sem crédito ou limite de gasto | 402; 429 com `enforced_spend_limit_reached`; 400 cujo texto fala de crédito ou de limite de uso |
| Modelo desligado ou sem acesso | 404 |
| Modelo que não serve, ou transcrição longa demais | 400 |
| Muitos pedidos ou API sobrecarregada | 429 e 529 |
| Recusa | 200, com `stop_reason: "refusal"` |

O texto de um erro 400 é lido porque só ele separa a falta de crédito de um modelo que não serve. Ele nunca é mostrado nem vai para o log. Se o texto mudar, a pessoa vê a mensagem de modelo que não serve. Ao listar modelos, um 400 vira "chave não aceita".

**Troca de provedor.** O botão "Trocar chave" vira "Trocar" e abre a janela no provedor atual. Ao conectar outro, depois dos testes: a nova chave é guardada, as configurações mudam, a geração automática é desligada e a chave antiga é apagada. Trocar o provedor na janela limpa a chave digitada, para que ela nunca vá para a empresa errada.

**Aviso.** O texto comum diz o que é enviado e quem cobra. Cada provedor tem a sua parte:

- OpenAI: guarda por até 30 dias; assinaturas do ChatGPT não incluem a API.
- Anthropic: apaga em até 30 dias, ou guarda por mais tempo o que for sinalizado por violar as regras de uso; os planos Max, Ultra e Team do Claude incluem créditos mensais de API, que precisam ser resgatados no claude.ai.

## Testes

- **Rust:** pedido, lista, resposta e erros, com respostas de exemplo. Nenhum erro mostra parte da chave.
- **Interface:** conectar o Claude, trocar de provedor, avisos e links de cada um.
- **À mão, com uma chave real:** conectar, resumir e trocar de provedor.

## Fontes

Consultadas em 22/12/2026: [modelos](https://platform.claude.com/docs/en/api/models/list), [erros](https://platform.claude.com/docs/en/api/errors), [limites](https://platform.claude.com/docs/en/api/rate-limits), [formato da resposta](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), [créditos dos planos](https://platform.claude.com/docs/en/about-claude/api-credits-for-subscribers) e [retenção](https://privacy.claude.com/en/articles/7996866-how-long-do-you-store-my-organization-s-data).
