#!/bin/bash
# Script para usar os modelos OpenCode gratuitos via cURL
# Não precisa de chave API - é gratuito!

MODEL="${1:-kimi-k2.5-free}"
MENSAGEM="${2:-Olá! Quem é você?}"

curl -s -X POST "https://opencode.ai/zen/v1/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer qualquer-coisa" \
  -d "{
    \"model\": \"$MODEL\",
    \"messages\": [{\"role\": \"user\", \"content\": \"$MENSAGEM\"}]
  }" | jq -r '.choices[0].message.content'
