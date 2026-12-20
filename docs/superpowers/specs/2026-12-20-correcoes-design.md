# Correções de nomes: design

Data: 2026-12-20. Estado: aprovado em 2026-12-20.

Itens marcados com **(proposta)** são decisões de quem escreveu, aprovadas junto com o documento.

## Intenção

O modelo erra nomes próprios, como "Grisca" no lugar de "Griska". A pessoa cadastra pares "errado → certo", e o app corrige o texto novo do ditado e da transcrição das gravações.

## Objetivos

- Corrigir, sem trabalho manual, os nomes que o modelo sempre erra.
- Valer igual para o ditado e para as gravações.

## Fora desta etapa

- Corrigir transcrições já salvas. **(decisão do usuário)**
- Uma lista por idioma. O modelo não informa o idioma falado.
- Troca por semelhança de som ou de grafia.

## O que seria um fracasso

Trocar uma palavra que estava certa sem que a pessoa tenha pedido.

## Abordagens

| | Como funciona | Troca |
|---|---|---|
| A | Troca exata, depois do modelo, de pares cadastrados | previsível; cada variação errada precisa de uma linha |
| B | Só a palavra certa, com troca por semelhança | menos cadastro; troca palavras certas sem avisar, e a semelhança muda com o idioma |
| C | Passar o vocabulário ao modelo | o Parakeet TDT pela ONNX não oferece isso de forma simples |

**Decisão do usuário:** A, por ser previsível. O pior caso é um nome continuar errado, nunca um texto certo virar errado.

## Comportamento

### Regras da troca

- Vale para a palavra inteira. "Grisca" não muda dentro de "Griscada".
- Não diferencia maiúsculas: "grisca", "Grisca" e "GRISCA" viram o texto certo.
- Os acentos contam: "Gríska" e "Grisca" são pares diferentes. Em português e em francês, o acento muda a palavra.
- Funciona com letras de qualquer alfabeto, como o cirílico. O Parakeet v3 reconhece 25 idiomas europeus, todos com espaço entre as palavras.
- A pontuação ao redor fica: "Grisca," vira "Griska,".
- Aceita mais de uma palavra, dos dois lados. Se uma correção estiver dentro de outra, a mais longa vence.
- O texto certo entra exatamente como a pessoa digitou.
- Uma só lista, para todos os idiomas.

### Onde vale

- Todo texto novo do ditado e da transcrição das gravações.
- Uma mudança na lista vale a partir da próxima frase do ditado ou do próximo trecho da transcrição, mesmo com eles em andamento. **(proposta)**

### Tela (proposta)

Uma categoria nova em Configurações, "Transcrição", com o cartão "Correções":

```
Correções
Troca palavras que o modelo escreve errado, no ditado e nas gravações novas.
┌──────────────┐   ┌──────────────┐
│ Grisca       │ → │ Griska       │  [🗑]
└──────────────┘   └──────────────┘
[+ Adicionar correção]
```

- Linhas com um dos lados vazio são ignoradas.
- Um "errado" repetido mostra um aviso na linha. Vale a primeira.

## Construção (proposta)

- A lista fica no `settings.json`, campo `corrections`, uma lista de pares `{ "from": "...", "to": "..." }`.
- A troca é uma função do Rust, aplicada num ponto só, sobre o resultado de `plain_text`. Esse resultado é usado pelo ditado (`dictation/mod.rs`) e pelas linhas das gravações (`to_line`, em `transcription/transcript.rs`).
- Limites de palavra com `char::is_alphanumeric`, e comparação com `to_lowercase`, ambos Unicode.

## Testes

- Automatizados da troca: palavra inteira, maiúsculas, acento, cirílico, pontuação, várias palavras, sobreposição e lista vazia.
- Da tela: adicionar, editar, excluir e o aviso de repetido.
- Traduções nos 7 idiomas da interface.
- Manual, no Linux: cadastrar "Grisca → Griska", ditar e transcrever uma gravação.

## A cargo de quem implementa

Nomes internos, como a lista chega ao ditado e à transcrição em andamento, e detalhes visuais, seguindo os componentes existentes e `src/styles/tokens.css`. Ao terminar, marcar o item em `docs/PENDENCIAS.md`.
