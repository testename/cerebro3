# RESUMO COMPLETO — PROJETO AIONUI / AION-CLAW
**Gerado em:** 15 de Maio de 2026  
**Fonte:** Consolidação de todos os documentos do repositório raiz

---

## 1. O QUE É ESTE PROJETO

O **AionUI** é uma interface de agentes de IA construída sobre dois motores:

| Componente | Tecnologia | Papel |
|---|---|---|
| **aion-claw** | Rust (binário) | Motor de execução — gerencia sessão, tools, providers, MCP |
| **fala (aionui)** | Bun + React | Interface — servidor web, UI, MCP servers JS, proxy de IA |

O fluxo é: `Browser → fala/aionui (porta 8081) → aion-claw (binário Rust) → Replit modelfarm (localhost:1106) → APIs de IA`

---

## 2. ESTRUTURA DO REPOSITÓRIO

```
/
├── motor8/motor2/
│   ├── aion-claw/                  ← Motor Rust (engine do agente)
│   │   ├── crates/aion-claw-bin/   ← Binário principal
│   │   └── brain/crates/           ← Runtime, API, Tools, Plugins...
│   └── fala/aionui/                ← Interface web (AionUI)
│       ├── dist-server/server.mjs  ← Servidor Bun/Express (pré-compilado)
│       ├── mcp-servers/            ← Servidores MCP em JavaScript
│       ├── resources/bundled-aion-claw/ ← Binário aion-claw em uso
│       ├── bin/aionrs              ← Symlink para o binário
│       └── start-dev.sh            ← Script de inicialização
├── MOTOR3/aion-claw/               ← Versão de referência do motor (com todos os fixes)
├── RESUMO_COMPLETO.md              ← Este arquivo
├── AUDIT_AION_CLAW.md              ← Auditoria completa Fases 1-5
├── BUGS_AION_CLAW.txt              ← Relatório de bugs corrigidos
├── analise-gaps-motor-codificacao.txt ← Análise de gaps vs estado da arte
├── GUIA_SETUP_COMPLETO.txt         ← Guia passo a passo para subir o AionUI
├── SOLUCAO_AIONUI_REPLIT.txt       ← Causa raiz + solução do erro INVALID_ENDPOINT
├── setup.sh                        ← Script de setup automatizado
└── log.txt / arquivos.txt          ← Logs e listagem de arquivos (referência)
```

---

## 3. PROVIDERS DE IA DISPONÍVEIS

| Provider | Endpoint (modelfarm Replit) | Modelos padrão |
|---|---|---|
| **OpenAI** | `localhost:1106/modelfarm/openai/chat/completions` *(sem /v1)* | gpt-4.1, gpt-4.1-mini, o4-mini, o3 |
| **Anthropic** | `localhost:1106/modelfarm/anthropic/v1/messages` | claude-haiku-4-5, claude-sonnet-4-5 |
| **Gemini** | `localhost:1106/modelfarm/gemini/...` | gemini-2.5-flash, gemini-2.5-pro |
| **OpenRouter** | `localhost:1106/modelfarm/openrouter/...` | llama-3.3-70b, grok-3, deepseek-v3 |

> ⚠️ **Atenção crítica:** O modelfarm OpenAI do Replit usa `/chat/completions` (SEM `/v1`), diferente da API oficial. Um proxy local (openai-proxy.mjs na porta 3033) normaliza isso automaticamente.

---

## 4. MCP SERVERS (camada JavaScript no fala)

### executor-mcp v2.0.0
Ferramentas de execução e sistema de arquivos:
- `run_shell` — executa comandos shell (cwd configurável, max 120s, buffer 10MB)
- `read_file` — lê arquivos (limite 5MB)
- `write_file` — escreve arquivos
- `list_directory` — lista diretórios (path.join correto)
- `python_repl` — REPL Python nativo (spawn direto, multiline)
- `sql_query` — queries SQLite (in-memory ou arquivo)
- **Truncação:** todos os outputs cortados em 50.000 chars com mensagem de paginação

### workflow-mcp v1.0.0
- `create_workflow`, `list_workflows`, `run_workflow`, `delete_workflow`
- Execução async (sem spawnSync bloqueante)
- Timeout por step configurável (máx 300s)
- Detecção de colisão de nomes

### multiagent-mcp v3.0.0
- `ask_openai` — chama GPT via modelfarm
- `ask_anthropic` — chama Claude via modelfarm
- `ask_gemini` — chama Gemini nativo via API real (não via OpenAI compat)
- `ask_best` — roteamento automático por complexidade:
  - `fast` → gpt-4.1-mini (prompts curtos)
  - `quality` → gpt-4.1 (implementação)
  - `reasoning` → o4-mini (análise/arquitetura)
- `ask_parallel` — queries simultâneas a múltiplos modelos
- Timeout 60s por chamada (AbortController)
- max_tokens padrão: 4096

### registry-mcp v2.0.0
- `list_all_capabilities` — lista todos os servers e tools
- `suggest_for_task` — sugere server ideal por keywords
- `get_server_status` — status dos servers (path dinâmico, sem hardcode)

### git-mcp v1.0.0 *(novo)*
8 ferramentas Git estruturadas:
- `git_status`, `git_diff`, `git_log`, `git_commit`
- `git_push`, `git_pr`, `git_branch`, `git_stash`

### shared/mcpBase.mjs
- Erros retornam `{ isError: true }` (formato MCP correto)
- Paginação `cursor/nextCursor` em `tools/list` (50 tools/página)
- `prompts/list` e `prompts/get` implementados

---

## 5. MOTOR AION-CLAW (Rust) — CAPACIDADES

### Tools (53 registradas)
| Categoria | Tools |
|---|---|
| Arquivo | bash, read_file, write_file, edit_file, glob_search, grep_search, repo_map |
| Web | WebFetch, WebSearch |
| Agentes/Workers | TaskCreate/Get/List/Stop/Update/Output, WorkerCreate/Get/Observe/... (15) |
| Time/Team | TeamCreate/Delete, CronCreate/Delete/List |
| LSP | Diagnostics, Hover, Definition, References, Completion, Symbols, Format |
| MCP | ListMcpResources, ReadMcpResource, McpAuth, MCP, RemoteTrigger |
| Produtividade | TodoWrite, Skill, Agent, ToolSearch, Sleep, Config, SendUserMessage |
| Modos | EnterPlanMode, ExitPlanMode, StructuredOutput, REPL, PowerShell, AskUserQuestion |

### Providers suportados
- Anthropic (API key + Bearer + OAuth PKCE)
- OpenAI-compat: OpenAI, xAI (Grok), DashScope (Qwen)
- Gemini via multiagent MCP

### Infraestrutura
- Session persistence: JSONL com escrita atômica
- Context compaction: 800K chars threshold, 40 msgs mantidas, 8K chars resumo
- BranchLock, GreenContract (4 níveis), PolicyEngine, RecoveryRecipes
- Worker boot state machine com trust gates
- Plan Mode: separação planejamento/execução
- Thinking budget: `--thinking-budget N`
- Analytics: estatísticas de uso por tool por sessão

---

## 6. BUGS CORRIGIDOS — HISTÓRICO COMPLETO

### Camada JS — MCP Servers (17 bugs, todos resolvidos)

| Bug | Arquivo | Problema | Correção |
|---|---|---|---|
| BUG-001 | registry/index.mjs | MCP_BASE hardcoded | `import.meta.url` dinâmico |
| BUG-002 | multiagent/index.mjs | ask_gemini usava GPT silenciosamente | `callGemini()` real via modelfarm |
| BUG-003 | multiagent/index.mjs | Modelos desatualizados (gpt-4o) | gpt-4.1, o4-mini, gemini-2.5-flash |
| BUG-004 | multiagent/index.mjs | max_tokens 1024 truncava respostas | Padrão 4096, configurável |
| BUG-005 | multiagent/index.mjs | fetch() sem timeout travava processo | AbortController 60s |
| BUG-006 | multiagent/index.mjs | Gemini/OpenRouter ignorados | callGemini() + ask_best funcionais |
| BUG-007 | executor/index.mjs | list_directory com double-slash | path.join() correto |
| BUG-008 | executor/index.mjs | read_file sem limite (OOM) | Limite 5MB com erro claro |
| BUG-009 | executor/index.mjs | maxBuffer 1MB truncava builds | Elevado para 10MB |
| BUG-010 | workflow/index.mjs | Colisão de nomes de workflow | Detecção de colisão explícita |
| BUG-011 | executor/index.mjs | run_shell sem cwd | Parâmetro cwd adicionado |
| BUG-012 | executor/index.mjs | Mensagem genérica em timeout | Mensagem específica por tipo |
| BUG-013 | executor/index.mjs | Timeout irrestrito | Máximo 120s |
| BUG-014 | workflow/index.mjs | spawnSync bloqueava event loop | spawn async com Promises |
| BUG-015 | workflow/index.mjs | Timeout 30s hardcoded por step | timeout_ms configurável (máx 300s) |
| BUG-016 | shared/mcpBase.mjs | Erro de tool virava erro de protocolo | `{ isError: true }` conforme spec |
| BUG-017 | shared/mcpBase.mjs | tools/list sem paginação | cursor/nextCursor (50/página) |

### Camada Rust — aion-claw (9 bugs Fase 5 + 2 bugs anteriores)

| Bug | Arquivo | Problema | Correção |
|---|---|---|---|
| BUG-008-RS | bridge.rs | SSE reader bloqueava em stall de stream | SseLineReceiver + recv_timeout 60s |
| EDGE-003 | bridge.rs | reasoning_effort ignorado em OpenAI-compat | Detecta modelos o-series, injeta reasoning_effort |
| BUG-NEW-001 | worker_manager.rs | API key sempre injetada como ANTHROPIC | Match por provider: OpenAI/Bedrock/Anthropic |
| BUG-NEW-002 | worker_manager.rs | extract_plan_steps ignorava itens 10+ | trim_start_matches ao invés de strip_prefix |
| BUG-NEW-003 | mcp_client.rs | Sem retry em broken pipe na inicialização MCP | spawn_and_open tenta 2x com 500ms delay |
| BUG-NEW-004 | mcp_client.rs | Timeout MCP stdio fixo em 30s | `AION_MCP_TIMEOUT_SECS` env var configurável |
| BUG-NEW-005 | args.rs | session-id sem validação (path traversal) | `is_valid_session_id()` valida UUID v4 |
| BUG-NEW-006 | bridge.rs | 6 structs OpenAI non-streaming dead code | Removidos (eliminados 8 de 15 warnings) |
| BUG-NEW-007 | bridge.rs | ResponseBlock::Text nunca construído | Variante removida |
| BUG-NEW-008 | worker_manager.rs | WorkerStatus dead code | Campo status removido do WorkerHandle |
| BUG-NEW-009 | args.rs | `--flag` desconhecido ignorado silenciosamente | eprintln! warning visível |

### Features adicionadas ao aion-claw

| Feature | Arquivo | Descrição |
|---|---|---|
| **Repo Map** | bridge.rs | Tool `repo_map`: árvore de arquivos com tamanhos, max_depth, filtro por extensão |
| **Prompt Injection Guard** | bridge.rs | `sanitize_tool_output()`: detecta 17 padrões de injection em saída de tools externas |
| **MCP Prompts API** | bridge.rs + mcp_client.rs | `list_prompts`/`get_prompt` em stdio e HTTP; prompts expostos como tools para o LLM |
| **Thinking Budget** | args.rs + bridge.rs | `--thinking-budget N` na CLI, wired até a chamada de API |
| **Model Routing** | worker_manager.rs | `ask_best` com `detectComplexity()`: fast/quality/reasoning automático |

---

## 7. PROBLEMA CRÍTICO DO REPLIT — INVALID_ENDPOINT

### Causa raiz
O modelfarm OpenAI do Replit usa `/chat/completions` (sem `/v1`), mas o binary aion-claw constrói URLs com `/v1/chat/completions` (padrão da API oficial). O Anthropic funciona porque usa `/v1/messages` normalmente.

### Solução aplicada (dois componentes)
1. **openai-proxy.mjs** (porta 3033): proxy local que normaliza `/v1/chat/completions` → `/chat/completions` e corrige schemas `{"type":"object"}` sem `properties`
2. **Patch em buildProjectConfig** (dist-server/server.mjs): gera `.aionrs.toml` com `api_path = "/chat/completions"` para URLs localhost/modelfarm

### Segundo problema: schema inválido
O binary inclui a tool `StructuredOutput` em toda requisição com schema `{"type": "object"}` sem `properties`. O modelfarm rejeita isso. O proxy corrige injetando `"properties": {}` automaticamente.

---

## 8. SETUP — PASSO A PASSO

### Pré-requisito
Replit em branco, clonar o repo **com ponto no final** (path hardcoded em start-dev.sh):
```bash
git clone <URL_DO_REPOSITORIO> .
```

### Passo 1 — Rodar setup.sh
```bash
bash setup.sh
```
Faz: `bun install` + `bun run build:renderer:web` + verifica env vars

### Passo 2 — Conectar integrações de IA (via Replit Agent)
```javascript
// No code_execution do Replit Agent:
await setupReplitAIIntegrations({ providerSlug: "openai",     providerUrlEnvVarName: "AI_INTEGRATIONS_OPENAI_BASE_URL",     providerApiKeyEnvVarName: "AI_INTEGRATIONS_OPENAI_API_KEY" });
await setupReplitAIIntegrations({ providerSlug: "anthropic",  providerUrlEnvVarName: "AI_INTEGRATIONS_ANTHROPIC_BASE_URL",  providerApiKeyEnvVarName: "AI_INTEGRATIONS_ANTHROPIC_API_KEY" });
await setupReplitAIIntegrations({ providerSlug: "gemini",     providerUrlEnvVarName: "AI_INTEGRATIONS_GEMINI_BASE_URL",     providerApiKeyEnvVarName: "AI_INTEGRATIONS_GEMINI_API_KEY" });
await setupReplitAIIntegrations({ providerSlug: "openrouter", providerUrlEnvVarName: "AI_INTEGRATIONS_OPENROUTER_BASE_URL", providerApiKeyEnvVarName: "AI_INTEGRATIONS_OPENROUTER_API_KEY" });
```

### Passo 3 — Iniciar o servidor
```bash
PORT=8081 bash motor8/motor2/fala/aionui/start-dev.sh
```

### Credenciais de acesso
```
URL:   http://localhost:8081 (externa: porta 80)
User:  admin
Pass:  1Aj55VxNvvNb  (ver ADMIN_CREDENTIALS.txt — muda entre sessões)
```

### Verificações
```bash
curl -o /dev/null -w "%{http_code}" http://localhost:8081/         # → 200
curl http://localhost:8081/api/auth/user                            # → {"success":false,...}
```

---

## 9. ERROS COMUNS E SOLUÇÕES

| Erro | Causa | Solução |
|---|---|---|
| `INVALID_ENDPOINT: POST /v1/chat/completions` | Patch não aplicado ou proxy não rodando | Reiniciar via start-dev.sh (inclui proxy) |
| `No AI integration env vars found` | setupReplitAIIntegrations não executado | Executar Passo 2 acima |
| `No renderer build found` | out/renderer/ não existe | `bash setup.sh` |
| `pnpm: command not found` | Workflows secundários, não o AionUI | Ignorar completamente |
| `Package libsecret-1 was not found` | keytar tentando compilar para Electron | Ignorar completamente |
| Senha admin inválida | Banco SQLite recriado com UUID novo | Fazer login pela UI (cria novo admin) |

---

## 10. STATUS ATUAL DO MOTOR (Maio 2026)

### Funcional 100%
- ✅ 53 tools (arquivo, web, LSP, workers, tasks, MCP, git, Python, SQL)
- ✅ 4 providers de IA (OpenAI, Anthropic, Gemini, OpenRouter)
- ✅ MCP stdio + HTTP/Streamable com OAuth
- ✅ MCP Prompts API (list/dispatch/exposição como tools)
- ✅ Retry automático em broken pipe MCP (BUG-NEW-003)
- ✅ Timeout configurável `AION_MCP_TIMEOUT_SECS` (BUG-NEW-004)
- ✅ API key correta por provider (BUG-NEW-001)
- ✅ Planos com 10+ passos (BUG-NEW-002)
- ✅ Validação UUID session ID (BUG-NEW-005)
- ✅ Thinking budget CLI (--thinking-budget N)
- ✅ Context compaction 40 msgs, 8K chars de resumo
- ✅ Tool output truncado em 50K chars
- ✅ Prompt Injection Guard (17 padrões detectados)
- ✅ Repo Map tool
- ✅ Plan Mode, GreenContract, PolicyEngine, BranchLock
- ✅ Git tools estruturados (8 tools)
- ✅ Python REPL + SQL nativo
- ✅ Model routing automático (ask_best)
- ✅ **Binário release compilado e instalado** (9MB, 77/77 testes passando)

### Pendente (deferred — alta complexidade)
- ❌ Vision/Imagens (requer novos ContentBlock types)
- ❌ PDF reading nativo (dependência lopdf)
- ❌ Busca semântica AST (tree-sitter)
- ❌ OpenTelemetry OTLP exporter
- ❌ MCP WebSocket transport
- ❌ Auto-failover de provider em 429/503
- ❌ 19 testes de integração MCP stdio falhando (investigação pendente)
- ❌ Migração bridge.rs → ConversationRuntime (refactor 2-3 semanas)

### Parcial
- ⚡ git_context dinâmico após commit/push (tools existem, hook pós-commit pendente)
- ⚡ Provider fallback (env vars documentadas, auto-switch pendente)

---

## 11. COMPARAÇÃO COM ESTADO DA ARTE

| Funcionalidade | aion-claw | Claude Code | Codex | Kiro |
|---|---|---|---|---|
| Ferramentas de arquivo | ✅ | ✅ | ✅ | ✅ |
| LSP completo | ✅ | ✅ | ✅ | ✅ |
| MCP stdio | ✅ | ✅ | ✅ | ✅ |
| MCP HTTP/Streamable | ✅ | ✅ | — | — |
| MCP Prompts | ✅ | ✅ | — | — |
| Multi-provider LLM | ✅ | — | — | — |
| Worker/Multi-agente | ✅ | ✅ | ✅ | ✅ |
| Plan Mode | ✅ | ✅ | — | ✅ |
| Thinking budget | ✅ | ✅ | — | — |
| Tool output truncation | ✅ | ✅ | ✅ | ✅ |
| Model routing automático | ✅ | — | ✅ | — |
| Git tools estruturados | ✅ | parcial | ✅ | ✅ |
| Browser automation | ✅ conf. | parcial | ✅ | — |
| Python REPL | ✅ | ✅ | ✅ | ✅ |
| SQL nativo | ✅ | — | ✅ | — |
| Gemini nativo | ✅ | — | — | — |
| Prompt Injection Guard | ✅ | — | — | — |
| Vision/Imagens | ❌ | ✅ | ✅ | ✅ |
| PDF reading | ❌ | — | ✅ | — |
| Telemetria OTLP | ❌ | — | ✅ | — |

---

## 12. ARQUITETURA DE COMUNICAÇÃO

```
[Browser]
    │ HTTP/WebSocket (porta 8081 → externa 80)
    ▼
[fala/aionui — dist-server/server.mjs — Bun + Express]
    │ PATCH: normalizeNewApiBaseUrl retorna rootUrl para modelfarm
    │
    ├── Serve out/renderer/ (React, gerado pelo setup)
    ├── REST API (/api/*)
    ├── WebSocket Bridge (JWT auth)
    └── spawn stdin/stdout JSON-RPC
            │
            ▼
    [aion-claw — binário Rust]  ← resources/bundled-aion-claw/linux-x64/aion-claw
            │
            ├── [executor-mcp]     python_repl, sql_query, shell, files
            ├── [workflow-mcp]     pipelines de steps
            ├── [multiagent-mcp]   ask_best, ask_gemini, ask_parallel
            ├── [registry-mcp]     descoberta de capabilities
            └── [git-mcp]          8 tools git estruturados
                    │
                    ▼
    [openai-proxy.mjs — porta 3033]  ← normaliza /v1/ e schemas
            │
            ▼
    [Replit modelfarm — localhost:1106]
        /modelfarm/openai/chat/completions     → OpenAI  ✅
        /modelfarm/anthropic/v1/messages       → Anthropic ✅
        /modelfarm/gemini/...                  → Gemini ✅
        /modelfarm/openrouter/...              → OpenRouter ✅
```

---

*Documento gerado automaticamente a partir de: AUDIT_AION_CLAW.md, BUGS_AION_CLAW.txt, analise-gaps-motor-codificacao.txt, GUIA_SETUP_COMPLETO.txt, SOLUCAO_AIONUI_REPLIT.txt, setup.sh — 15/05/2026*
