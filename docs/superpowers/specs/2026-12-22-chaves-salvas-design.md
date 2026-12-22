# Guardar a chave de cada provedor

## Intenção

Trocar de provedor, para comparar ou economizar, sem colar a chave de novo a cada vez. Hoje, a troca apaga a chave anterior.

Muda a "Troca de provedor" de `2026-12-22-claude-design.md`. O resto dos designs de resumo continua valendo.

## Fora do escopo

- Mais de um provedor em uso ao mesmo tempo, ou escolher um a cada resumo.
- Mostrar a chave salva, ou parte dela.

## Abordagens

1. **Perguntar ao cofre quando a pessoa escolhe o provedor.** Escolhida. A resposta é sempre verdadeira, mesmo se a chave for apagada por fora.
2. Anotar nas configurações quem tem chave. A anotação pode ficar errada.
3. Vários provedores conectados. Mais flexível, mas complica a tela.

## Comportamento

Na janela de conexão, um provedor com chave salva mostra "Chave salva neste computador" no lugar do campo:

- **Continuar** testa a chave salva e abre a lista de modelos, já no último usado com aquele provedor, se ele ainda existir.
- **Usar outra chave** mostra o campo. A nova só substitui a antiga depois dos testes.
- **Esquecer chave** apaga a daquele provedor e volta ao campo. Se for o provedor em uso, também desconecta.

Se o cofre não responder, a janela mostra o erro e o campo.

Ao trocar, as chaves ficam, e a geração automática é desligada, para outra conta não ser cobrada sem a pessoa pedir. **Desconectar** apaga só a chave do provedor em uso.

A chave nunca volta para a interface, que só sabe se há uma. O último modelo de cada provedor deixado fica nas configurações, em `summaryModels`.

## Testes

- **Rust:** as configurações guardam os modelos, e um arquivo antigo continua valendo.
- **Interface:** voltar a um provedor, usar outra chave, esquecer a do provedor em uso e a de outro, cofre sem resposta, e trocar sem apagar.
- **À mão:** trocar entre dois provedores reais e voltar.
