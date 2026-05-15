# Como Usar os Arquivos de Setup

## Os 2 Arquivos

```
SETUP/
  DEPLOY_GUIDE.md   ← Guia técnico completo (bugs, passos, comandos, provas)
  COMO_USAR.md      ← Este arquivo (como referenciar o guia em sessões novas)
```

---

## CENÁRIO 1 — Nova sessão no MESMO projeto Replit

O projeto já está instalado, você só abre uma nova conversa com o agente.
O servidor pode ter parado. O que fazer:

**Diga ao agente:**
> "Leia o arquivo `motor8/motor2/fala/SETUP/DEPLOY_GUIDE.md`, seção 'ESTADO ATUAL', e reinicie o servidor AionUI."

O agente vai:
1. Ler o guia
2. Verificar que tudo está instalado (node_modules, renderer, binário aion-claw)
3. Reiniciar o workflow AionUI na porta 8081

Isso leva ~30 segundos.

---

## CENÁRIO 2 — Começar do ZERO em projeto Replit novo

Você criou um projeto Replit em branco.

**Diga ao agente:**
> "Leia o arquivo `motor8/motor2/fala/SETUP/DEPLOY_GUIDE.md` e siga todos os passos para fazer o deploy do AionUI com o motor aion-claw."

O agente vai seguir os 11 passos: instalar runtimes, compilar aion-claw do fonte, configurar AI integrations, iniciar servidor.

Tempo estimado: 10-15 minutos.

---

## ARQUITETURA RESUMIDA

```
motor8/motor2/fala/aionui/                ← App AionUI (servidor web)
motor8/motor2/aion-claw/                  ← Motor Rust (engine do agente)
  target/release/aion-claw               ← Binário compilado (~9MB, release)
  → copiado como →
motor8/motor2/fala/aionui/resources/bundled-aion-claw/linux-x64/aion-claw
```

O servidor (`dist-server/server.mjs`) busca o motor em `resources/bundled-aion-claw/linux-x64/aion-claw`.

---

## VERIFICAÇÃO RÁPIDA (em qualquer sessão)

Cole isso para checar se tudo está OK:

```bash
echo "=== BINÁRIO MOTOR ===" && \
  ls -lh /home/runner/workspace/motor8/motor2/fala/aionui/resources/bundled-aion-claw/linux-x64/aion-claw && \
echo "=== RENDERER ===" && \
  ls /home/runner/workspace/motor8/motor2/fala/aionui/out/renderer/index.html && \
echo "=== NATIVO SQLite ===" && \
  ls /home/runner/workspace/motor8/motor2/fala/aionui/node_modules/better-sqlite3/build/Release/better_sqlite3.node && \
echo "=== AI VARS ===" && \
  env | grep AI_INTEGRATIONS | wc -l && \
echo "=== SERVIDOR ===" && \
  curl -s -o /dev/null -w "%{http_code}" http://localhost:8081/
```

Esperado:
- Binário: ~9MB (aion-claw release, com todos os bug fixes + Mimo provider)
- Renderer: `index.html` existe
- SQLite: `better_sqlite3.node` existe
- AI vars: 8 (ou 10 se MIMO configurado)
- Servidor: 200

---

## MOTOR AION-CLAW — O QUE ESTÁ IMPLEMENTADO

O aion-claw tem 5 fases completas (confirmado em `motor8/motor2/aion-claw/AUDIT.md`):

| Fase | O que faz |
|------|-----------|
| Fase 1 | Fundação: wiring LLM API, tool loop, histórico JSONL, aprovação de tools, hooks |
| Fase 2 | Brain: MCP HTTP/SSE com session_id, LSP (tsc+cargo check), OAuth PKCE, permissões |
| Fase 3 | Diferenciadores: plan mode, parallel tool calls, sub-agentes |
| Fase 4 | Analytics: repo_map, prompt injection guard, context compaction |
| Fase 5 | Bug fixes: API key por provider, retry MCP, timeout configurável, UUID path traversal |

### Providers disponíveis no motor

| Provider | Comando CLI | Observação |
|---|---|---|
| Anthropic | `--provider anthropic` | Claude Haiku/Sonnet/Opus |
| OpenAI | `--provider openai` | GPT-4.1, o4-mini, o3 |
| Bedrock | `--provider bedrock` | AWS via compat |
| Mimo | `--provider mimo` | Xiaomi Mimo v2.5-pro (gratuito, sem auth) |

### MCP Servers disponíveis no fala

| Server | Ferramentas |
|---|---|
| executor-mcp | run_shell, read_file, write_file, list_directory, python_repl, sql_query |
| workflow-mcp | create/list/run/delete_workflow |
| multiagent-mcp | ask_openai, ask_anthropic, ask_gemini, ask_mimo, ask_best, ask_parallel |
| registry-mcp | list_all_capabilities, suggest_for_task, get_server_status |
| git-mcp | git_status, git_diff, git_log, git_commit, git_push, git_pr, git_branch, git_stash |

---

## LOGS DO WORKFLOW — O QUE INDICA SUCESSO

Quando o AionUI está rodando 100%, os logs mostram:
```
[Replit AI] Providers ready: Replit AI · OpenAI, Replit AI · Anthropic, Replit AI · Gemini, Replit AI · OpenRouter
[Replit MCP] Servers ready: executor-mcp, workflow-mcp, multiagent-mcp, registry-mcp, git-mcp
[AgentRegistry] found 2 agents: Aion CLI, Gemini CLI
[WebUI] Serving renderer from: /home/runner/workspace/motor8/motor2/fala/aionui/out/renderer
[server] WebUI running on http://0.0.0.0:8081
```

E `curl -s -o /dev/null -w "%{http_code}" http://localhost:8081/` retorna `200`.

---

## MIMO — MODELO GRATUITO DA XIAOMI

O Mimo (mimo-v2.5-pro) é um modelo de IA gratuito, sem necessidade de API key real.

**Endpoint:** `https://opengateway.gitlawb.com/v1/xiaomi-mimo/chat/completions`
**Auth:** `Bearer qualquer` (aceita qualquer valor)
**Interface:** OpenAI-compatible (chat/completions)

Usar via MCP (no agente):
```
ask_mimo("Olá! Quem é você?")
```

Usar via CLI direto:
```bash
aion-claw --provider mimo --model mimo-v2.5-pro --json-stream
```
