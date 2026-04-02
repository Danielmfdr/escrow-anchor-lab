# AGENTS.md — Escrow Anchor demo

Você está trabalhando em um projeto demonstrativo de Solana usando Anchor.

## Objetivo
Criar um programa `escrow_anchor_demo` em Anchor, simples mas correto, que demonstre:
- PDAs com `seeds` e `bump`
- inicialização de contas
- CPIs com SPL Token para depósito e liberação
- validações claras e erros customizados
- testes automatizados com `anchor test`
- deploy em devnet e README claro

## Restrições do projeto
- Mantenha o escopo pequeno e didático.
- Prefira legibilidade e confiabilidade em vez de abstrações excessivas.
- Use Anchor como framework principal.
- A suite principal deve rodar com `anchor test`.
- O deploy final deve ser em devnet.
- O RPC do projeto deve ser Helius no fluxo de devnet.

## Arquitetura desejada
Implementar um escrow de troca simples entre duas partes:
- maker cria a oferta
- taker entra no escrow
- maker deposita seu token A em um vault PDA
- taker deposita seu token B em outro vault PDA
- cada lado confirma
- quando ambos confirmarem, a instrução `settle` libera:
  - token A para o taker
  - token B para o maker
- incluir `cancel` somente se ainda não estiver totalmente confirmado/settled, se isso não complicar demais

## Preferências técnicas
- Use `anchor_spl::token_interface` e `transfer_checked` quando fizer sentido.
- Use ATAs dos usuários e vaults controlados por PDA.
- Use `has_one`, `constraint`, `seeds`, `bump` e checagens de signer/dono quando útil.
- Escreva erros customizados com `#[error_code]`.
- Gere uma estrutura de testes TypeScript simples e robusta.

## Entregáveis no repositório
- código do programa Anchor
- testes mínimos passando
- README com Program ID placeholder e instruções de build/test/deploy
- instruções de como configurar Helius RPC

## O que evitar
- dependências desnecessárias
- arquitetura complexa de múltiplos programas
- recursos que desviem do objetivo do desafio
