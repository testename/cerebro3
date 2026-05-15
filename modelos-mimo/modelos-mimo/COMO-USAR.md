# Como Usar o MiMo em Outro Programa

> ✅ Testado e funcionando em 15/Mai/2026.
> ⚠️ Use sempre `opengateway.gitlawb.com` — o domínio `api.gitlawb.com` não existe.

## Resumo Rápido

**Base URL:** `https://opengateway.gitlawb.com/v1/xiaomi-mimo`
**API Key:** Não precisa — use qualquer string
**Protocolo:** OpenAI-compatível

---

## Python

```python
from openai import OpenAI

client = OpenAI(
    api_key="qualquer-coisa",
    base_url="https://opengateway.gitlawb.com/v1/xiaomi-mimo"
)

response = client.chat.completions.create(
    model="mimo-v2.5-pro",
    messages=[{"role": "user", "content": "Sua pergunta aqui"}]
)

print(response.choices[0].message.content)
```

---

## JavaScript / Node.js

```javascript
const response = await fetch("https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions", {
    method: "POST",
    headers: {
        "Content-Type": "application/json",
        "Authorization": "Bearer qualquer-coisa"
    },
    body: JSON.stringify({
        model: "mimo-v2.5-pro",
        messages: [{ role: "user", content: "Sua pergunta aqui" }]
    })
});

const data = await response.json();
console.log(data.choices[0].message.content);
```

---

## cURL

```bash
curl -X POST "https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer qualquer-coisa" \
  -d '{"model":"mimo-v2.5-pro","messages":[{"role":"user","content":"Olá"}]}'
```

---

## Modelos Disponíveis (todos testados e funcionando)

| Modelo | ID | Contexto | Velocidade |
|--------|-----|----------|------------|
| MiMo V2.5 Pro | `mimo-v2.5-pro` | 1M tokens | Normal |
| MiMo V2 Pro | `mimo-v2-pro` | 1M tokens | Normal |
| MiMo V2.5 | `mimo-v2.5` | 1M tokens | Normal |
| MiMo V2 Omni | `mimo-v2-omni` | 256K tokens | Normal |
| MiMo V2 Flash | `mimo-v2-flash` | 256K tokens | Rápido |

---

## Perguntas Frequentes

**Preciso de chave API?**
Não. Passe qualquer string como `Authorization: Bearer X`.

**Qual endpoint usar?**
Sempre `https://opengateway.gitlawb.com/v1/xiaomi-mimo` — não use `api.gitlawb.com` (domínio inexistente).

**Funciona offline?**
Não. Precisa de internet.

**Qual modelo usar?**
- Código complexo → `mimo-v2.5-pro`
- Uso geral → `mimo-v2-pro`
- Rápido → `mimo-v2-flash`
- Imagens → `mimo-v2-omni`
