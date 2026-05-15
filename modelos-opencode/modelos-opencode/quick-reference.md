# Referência Rápida - Modelos OpenCode

## Modelos Gratuitos Disponíveis (IDs Reais — Testados)

> ⚠️ **ATENÇÃO:** Os IDs documentados anteriormente (`kimi-k2.5-free`, `glm-5-free`, `minimax-m2.7-free`, `gpt-5-nano`, `nemotron-3-super-free`) **não funcionam** — retornam "Model not supported".
> Os IDs corretos estão abaixo.

| Modelo | ID Correto | Status |
|--------|-----------|--------|
| DeepSeek V4 Flash | `deepseek-v4-flash-free` | ✅ Disponível |
| Qwen 3.6 Plus | `qwen3.6-plus-free` | ✅ Disponível |
| MiniMax M2.5 | `minimax-m2.5-free` | ✅ Disponível |
| Ring 2.6 1T | `ring-2.6-1t-free` | ✅ Disponível |
| Trinity Large Preview | `trinity-large-preview-free` | ✅ Disponível |
| Nemotron 3 Super | `nemotron-3-super-free` | ✅ Disponível |

## Endpoint da API

```
POST https://opencode.ai/zen/v1/chat/completions
```

## Autenticação

> ⚠️ **REQUER API KEY REAL.** Diferente do que estava documentado, **o uso sem chave não funciona**.
> Obtenha sua chave em: https://opencode.ai/auth

```
Authorization: Bearer SUA_CHAVE_REAL_ZEN
```

## Exemplo de Requisição (cURL)

```bash
curl -X POST "https://opencode.ai/zen/v1/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE_REAL_ZEN" \
  -d '{
    "model": "deepseek-v4-flash-free",
    "messages": [
      {"role": "user", "content": "Olá!"}
    ]
  }'
```

## Listar Modelos Disponíveis

```bash
curl "https://opencode.ai/zen/v1/models" \
  -H "Authorization: Bearer SUA_CHAVE_REAL_ZEN"
```

## Parâmetros Comuns

| Parâmetro | Tipo | Descrição |
|-----------|------|-----------|
| `model` | string | ID do modelo (obrigatório) |
| `messages` | array | Lista de mensagens (obrigatório) |
| `temperature` | float | Criatividade (0.0-2.0) |
| `max_tokens` | int | Máximo de tokens na resposta |
| `stream` | boolean | Resposta em streaming |

## Configuração no AionUI

No AionUI, vá em **Configurações → Provedores** e selecione **OpenCode (Zen)**:
- Base URL: `https://opencode.ai/zen/v1`
- API Key: sua chave obtida em opencode.ai/auth
- Modelo: qualquer ID da tabela acima
