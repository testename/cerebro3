# Nemotron 3 Super Free

## Informações do Modelo

- **Nome**: Nemotron 3 Super Free
- **Provider**: NVIDIA
- **Status**: Disponível
- **ID do Modelo**: `nemotron-3-super-free`
- **Contexto**: 204K tokens
- **Max Tokens**: 128K

## Características

- Modelo da NVIDIA com suporte a reasoning
- Contexto grande de 204K tokens
- Ótimo para tarefas que exigem raciocínio profundo
- Gratuito sem necessidade de API key
- Disponível via OpenCode Zen

## Como Usar

### No OpenCode

```bash
/model nemotron-3-super-free
```

### Via Configuração

Edite `~/.config/opencode/config.json`:

```json
{
  "model": "nemotron-3-super-free"
}
```

### Via API

```bash
curl -X POST https://opencode.ai/zen/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE" \
  -d '{
    "model": "nemotron-3-super-free",
    "messages": [{"role": "user", "content": "Olá"}]
  }'
```

## Casos de Uso Recomendados

- Raciocínio matemático e lógico
- Tarefas que exigem pensamento estruturado
- Análise profunda de código
- Problemas de engenharia complexos
- Pesquisa e análise técnica
