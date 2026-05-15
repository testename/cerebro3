# Como Usar os Modelos OpenCode em Outro Programa

> ⚠️ **ATENÇÃO — Documentação anterior continha erros graves. Leia antes de usar.**
> Testado em 15/Mai/2026.

## O que mudou em relação à documentação anterior

| Antes (ERRADO) | Agora (CORRETO) |
|----------------|-----------------|
| "Não precisa de API key" | **Precisa de API key real** de opencode.ai/auth |
| IDs: `kimi-k2.5-free`, `glm-5-free` etc. | IDs corretos: `deepseek-v4-flash-free`, `kimi-k2.5` etc. |

## Resumo Rápido

**Base URL:** `https://opencode.ai/zen/v1`
**API Key:** Obrigatória — obtenha em https://opencode.ai/auth
**Protocolo:** OpenAI-compatível

---

## Python

```python
from openai import OpenAI

client = OpenAI(
    api_key="SUA_CHAVE_ZEN",  # obtenha em opencode.ai/auth
    base_url="https://opencode.ai/zen/v1"
)

response = client.chat.completions.create(
    model="deepseek-v4-flash-free",
    messages=[{"role": "user", "content": "Sua pergunta aqui"}]
)

print(response.choices[0].message.content)
```

---

## JavaScript / Node.js

```javascript
const response = await fetch("https://opencode.ai/zen/v1/chat/completions", {
    method: "POST",
    headers: {
        "Content-Type": "application/json",
        "Authorization": "Bearer SUA_CHAVE_ZEN"
    },
    body: JSON.stringify({
        model: "deepseek-v4-flash-free",
        messages: [{ role: "user", content: "Sua pergunta aqui" }]
    })
});

const data = await response.json();
console.log(data.choices[0].message.content);
```

---

## cURL

```bash
curl -X POST "https://opencode.ai/zen/v1/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer SUA_CHAVE_ZEN" \
  -d '{"model":"deepseek-v4-flash-free","messages":[{"role":"user","content":"Olá"}]}'
```

---

## Listar Modelos Disponíveis

```bash
curl "https://opencode.ai/zen/v1/models" \
  -H "Authorization: Bearer SUA_CHAVE_ZEN"
```

---

## Modelos Gratuitos Disponíveis

| Modelo | ID | Destaque |
|--------|-----|----------|
| DeepSeek V4 Flash | `deepseek-v4-flash-free` | Código, raciocínio |
| Qwen 3.6 Plus | `qwen3.6-plus-free` | Multilingual |
| MiniMax M2.5 | `minimax-m2.5-free` | Contexto grande |
| Ring 2.6 1T | `ring-2.6-1t-free` | Uso geral |
| Trinity Large Preview | `trinity-large-preview-free` | Preview experimental |
| Nemotron 3 Super | `nemotron-3-super-free` | Reasoning, NVIDIA |

---

## Perguntas Frequentes

**Preciso de chave API?**
Sim. Obtenha sua chave gratuita em https://opencode.ai/auth

**Os modelos `kimi-k2.5-free` e `glm-5-free` funcionam?**
Não — esses IDs retornam "Model not supported". Use os IDs da tabela acima.

**Qual modelo usar?**
- Código → `deepseek-v4-flash-free`
- Multilingual → `qwen3.6-plus-free`
- Reasoning → `nemotron-3-super-free`
- Contexto grande → `minimax-m2.5-free`
