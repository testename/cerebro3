# MiniMax M2.7 Free

## Informações do Modelo

- **Nome**: MiniMax M2.7 Free
- **Provider**: MiniMax
- **Status**: Disponível
- **ID do Modelo**: `minimax-m2.7-free`
- **Contexto**: 200K tokens

## Características

- Contexto grande de 200K tokens
- Suporte a reasoning
- Ótimo para documentos longos
- Gratuito sem necessidade de API key

## Como Usar

### No OpenCode

```bash
/model minimax-m2.7-free
```

### Via Configuração

Edite `~/.config/opencode/config.json`:

```json
{
  "model": "minimax-m2.7-free"
}
```

### Via API

```bash
curl -X POST https://opencode.ai/zen/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE" \
  -d '{
    "model": "minimax-m2.7-free",
    "messages": [{"role": "user", "content": "Olá"}]
  }'
```

## Casos de Uso Recomendados

- Análise de documentos longos
- Processamento de grandes arquivos de código
- Contextos que exigem muita memória
- Revisão de código extenso
- Tarefas com histórico grande de conversa
