# Modelos OpenCode via Zen API

Modelos de IA disponíveis através da API Zen do OpenCode.

> ⚠️ **ATENÇÃO — Leia antes de usar:**
> A documentação anterior continha erros graves. Esta versão foi auditada e testada em 15/Mai/2026.

## Bugs Corrigidos Nesta Versão

| Problema | Documentação Antiga (ERRADA) | Correto |
|----------|------------------------------|---------|
| IDs dos modelos gratuitos | `kimi-k2.5-free`, `glm-5-free` etc. | `deepseek-v4-flash-free`, `kimi-k2.5` etc. |
| Necessidade de API key | "Não precisa" | **Precisa** — obter em opencode.ai/auth |

## Modelos Disponíveis (IDs Reais Confirmados)

### Gratuitos (sufixo `-free`)

| Modelo | ID |
|--------|----|
| DeepSeek V4 Flash | `deepseek-v4-flash-free` |
| Qwen 3.6 Plus | `qwen3.6-plus-free` |
| MiniMax M2.5 | `minimax-m2.5-free` |
| Ring 2.6 1T | `ring-2.6-1t-free` |
| Trinity Large Preview | `trinity-large-preview-free` |
| Nemotron 3 Super | `nemotron-3-super-free` |

### Premium (requer créditos)

| Modelo | ID |
|--------|----|
| Kimi K2.5 | `kimi-k2.5` |
| GLM-5 | `glm-5` |
| MiniMax M2.7 | `minimax-m2.7` |
| GPT-5 Nano | `gpt-5-nano` |
| GPT-5 | `gpt-5` |

## Endpoint

```
Base URL: https://opencode.ai/zen/v1
Endpoint: https://opencode.ai/zen/v1/chat/completions
```

## Autenticação

**Requer API key real.** Obtenha em: https://opencode.ai/auth

```
Authorization: Bearer SUA_CHAVE_ZEN
```

## Como Conectar no AionUI

No AionUI, vá em **Configurações → Provedores** e selecione **OpenCode (Zen)**:
- Base URL: `https://opencode.ai/zen/v1`
- API Key: sua chave de opencode.ai/auth
- Modelos: qualquer ID da tabela acima

## Via API (Programático)

```bash
curl -X POST "https://opencode.ai/zen/v1/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE_ZEN" \
  -d '{
    "model": "deepseek-v4-flash-free",
    "messages": [
      {"role": "user", "content": "Sua mensagem aqui"}
    ]
  }'
```

## Listar Todos os Modelos

```bash
curl "https://opencode.ai/zen/v1/models" \
  -H "Authorization: Bearer SUA_CHAVE_ZEN"
```
