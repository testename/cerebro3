# Modelos MiMo via Opengateway

Documentação completa sobre os modelos MiMo disponíveis através do Gitlawb Opengateway.

> ✅ **Testado e funcionando em 15/Mai/2026.** Todos os 5 modelos confirmados operacionais.

## Modelos Disponíveis

| # | Modelo | ID | Status |
|---|--------|----|--------|
| 1 | MiMo V2.5 Pro | `mimo-v2.5-pro` | ✅ Funcionando |
| 2 | MiMo V2 Pro | `mimo-v2-pro` | ✅ Funcionando |
| 3 | MiMo V2.5 | `mimo-v2.5` | ✅ Funcionando |
| 4 | MiMo V2 Omni | `mimo-v2-omni` | ✅ Funcionando |
| 5 | MiMo V2 Flash | `mimo-v2-flash` | ✅ Funcionando |

## Endpoint Correto

> ⚠️ **IMPORTANTE:** Use `opengateway.gitlawb.com`, NÃO `api.gitlawb.com`.
> O domínio `api.gitlawb.com` não existe — não resolve DNS.

```
Base URL: https://opengateway.gitlawb.com/v1/xiaomi-mimo
Endpoint: https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions
```

## Autenticação

**Não precisa de chave API.** Use qualquer string como bearer token:
```
Authorization: Bearer qualquer-coisa
```

## Como Conectar no AionUI

No AionUI, vá em **Configurações → Provedores** e selecione **MiMo (Opengateway)**:
- Base URL: `https://opengateway.gitlawb.com/v1/xiaomi-mimo`
- API Key: `qualquer-coisa`
- Modelos disponíveis: veja tabela acima

## Via API (Programático)

```bash
curl -X POST "https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer qualquer-coisa" \
  -d '{
    "model": "mimo-v2.5-pro",
    "messages": [
      {"role": "user", "content": "Sua mensagem aqui"}
    ]
  }'
```

## Detalhes dos Modelos

Consulte os arquivos individuais na pasta para mais detalhes sobre cada modelo:

- [MiMo V2.5 Pro](./mimo-v2.5-pro.md)
- [MiMo V2 Pro](./mimo-v2-pro.md)
- [MiMo V2.5](./mimo-v2.5.md)
- [MiMo V2 Omni](./mimo-v2-omni.md)
- [MiMo V2 Flash](./mimo-v2-flash.md)
