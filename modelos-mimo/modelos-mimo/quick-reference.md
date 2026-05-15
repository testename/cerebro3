# Referência Rápida - Modelos MiMo

## IDs dos Modelos para API

| Modelo | ID | Testado |
|--------|-----|---------|
| MiMo V2.5 Pro | `mimo-v2.5-pro` | ✅ |
| MiMo V2 Pro | `mimo-v2-pro` | ✅ |
| MiMo V2.5 | `mimo-v2.5` | ✅ |
| MiMo V2 Omni | `mimo-v2-omni` | ✅ |
| MiMo V2 Flash | `mimo-v2-flash` | ✅ |

## Endpoint Correto da API

> ⚠️ **ATENÇÃO:** O endpoint correto é `opengateway.gitlawb.com` (não `api.gitlawb.com` — esse domínio não existe).

```
POST https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions
```

**Base URL para SDK OpenAI:**
```
https://opengateway.gitlawb.com/v1/xiaomi-mimo
```

## Autenticação

**Não precisa de chave API real.** Use qualquer string como bearer token:
```
Authorization: Bearer qualquer-coisa
```

## Exemplo de Requisição (cURL)

```bash
curl -X POST "https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer qualquer-coisa" \
  -d '{
    "model": "mimo-v2.5-pro",
    "messages": [
      {"role": "system", "content": "Você é um assistente útil."},
      {"role": "user", "content": "Explique como usar a API."}
    ],
    "temperature": 0.7,
    "max_tokens": 2048
  }'
```

## Parâmetros Comuns

| Parâmetro | Tipo | Descrição |
|-----------|------|-----------|
| `model` | string | ID do modelo (obrigatório) |
| `messages` | array | Lista de mensagens (obrigatório) |
| `temperature` | float | Criatividade (0.0-2.0) |
| `max_tokens` | int | Máximo de tokens na resposta |
| `top_p` | float | Nucleus sampling (0.0-1.0) |
| `stream` | boolean | Resposta em streaming |

## Qual Modelo Usar?

- **Precisão máxima?** → MiMo V2.5 Pro
- **Uso geral?** → MiMo V2 Pro
- **Equilíbrio?** → MiMo V2.5
- **Imagens?** → MiMo V2 Omni
- **Velocidade?** → MiMo V2 Flash

## Configuração no AionUI

No AionUI, vá em **Configurações → Provedores** e selecione **MiMo (Opengateway)**:
- Base URL: `https://opengateway.gitlawb.com/v1/xiaomi-mimo`
- API Key: `qualquer-coisa` (não é verificada)
- Modelo: qualquer ID da tabela acima
