# Kimi K2.5 Free

## Informações do Modelo

- **Nome**: Kimi K2.5 Free
- **Provider**: Moonshot AI
- **Status**: Recomendado (padrão)
- **ID do Modelo**: `kimi-k2.5-free`
- **Contexto**: 256K tokens

## Características

- Modelo mais avançado entre os gratuitos
- Maior capacidade de raciocínio (reasoning)
- Contexto enorme de 256K tokens
- Melhor desempenho em tarefas complexas
- Gratuito sem necessidade de API key

## Como Usar

### No OpenCode

```bash
/model kimi-k2.5-free
```

### Via Configuração

Edite `~/.config/opencode/config.json`:

```json
{
  "model": "kimi-k2.5-free"
}
```

### Via API

```bash
curl -X POST https://opencode.ai/zen/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE" \
  -d '{
    "model": "kimi-k2.5-free",
    "messages": [{"role": "user", "content": "Olá"}]
  }'
```

## Casos de Uso Recomendados

- Desenvolvimento de software complexo
- Análise de código avançada
- Tarefas de raciocínio lógico
- Geração de código de alta qualidade
- Resolução de problemas difíceis
