# GPT-5 Nano

## Informações do Modelo

- **Nome**: GPT-5 Nano
- **Provider**: OpenAI
- **Status**: Disponível
- **ID do Modelo**: `gpt-5-nano`
- **Contexto**: 128K tokens

## Características

- Modelo mais leve e rápido da OpenAI
- Menor latência entre os gratuitos
- Ideal para tarefas simples e rápidas
- Consumo eficiente de recursos
- Gratuito sem necessidade de API key

## Como Usar

### No OpenCode

```bash
/model gpt-5-nano
```

### Via Configuração

Edite `~/.config/opencode/config.json`:

```json
{
  "model": "gpt-5-nano"
}
```

### Via API

```bash
curl -X POST https://opencode.ai/zen/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE" \
  -d '{
    "model": "gpt-5-nano",
    "messages": [{"role": "user", "content": "Olá"}]
  }'
```

## Casos de Uso Recomendados

- Respostas rápidas em tempo real
- Automações que precisam de baixa latência
- Tarefas simples e repetitivas
- Interações conversacionais
- Quando velocidade é prioridade sobre profundidade
