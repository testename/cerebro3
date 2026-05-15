# GLM-5 Free

## Informações do Modelo

- **Nome**: GLM-5 Free
- **Provider**: Zhipu AI
- **Status**: Disponível
- **ID do Modelo**: `glm-5-free`
- **Contexto**: 128K tokens

## Características

- Suporte a reasoning (raciocínio)
- Excelente desempenho em português
- Modelo da série GLM (Zhipu)
- Gratuito sem necessidade de API key

## Como Usar

### No OpenCode

```bash
/model glm-5-free
```

### Via Configuração

Edite `~/.config/opencode/config.json`:

```json
{
  "model": "glm-5-free"
}
```

### Via API

```bash
curl -X POST https://opencode.ai/zen/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE" \
  -d '{
    "model": "glm-5-free",
    "messages": [{"role": "user", "content": "Olá"}]
  }'
```

## Casos de Uso Recomendados

- Uso geral do dia a dia
- Tarefas de programação
- Tradução e texto em português
- Raciocínio lógico
- Consultas técnicas
