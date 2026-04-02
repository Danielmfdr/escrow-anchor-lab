# escrow-anchor

Programa Anchor pequeno e didático para Solana que implementa um escrow SPL token ↔ SPL token.

O fluxo é simples:

1. o maker cria a oferta
2. o maker deposita o token A
3. o taker deposita o token B
4. os dois confirmam
5. o programa só libera os fundos quando ambos os depósitos e ambas as confirmações existirem

O objetivo do projeto é demonstrar uso correto de:

- PDAs com `seeds` e `bump`
- inicialização de contas em Anchor
- movimentação de tokens via CPI
- validações de contas e signers
- testes básicos com `anchor test`

## Status da entrega

- Programa Anchor: `escrow_anchor_demo`
- Devnet Program ID: `3TK4YnkqFZRdfKTcwRaU5puryDrhxR9EhXwiN6SfnJLm`
- RPC no fluxo de devnet: Helius
- Suite principal: `NO_DNA=1 anchor test`
- Estado atual: compila, testa e foi deployado em devnet

## O que o programa faz

O programa mantém um estado de escrow entre duas partes:

- `maker`: usuário que cria a oferta
- `taker`: contraparte esperada
- `mint_a`: token que o maker vai entregar
- `mint_b`: token que o taker vai entregar

O escrow guarda:

- quem são maker e taker
- quais são os mints aceitos
- quanto cada lado deve depositar
- flags de depósito, confirmação, `settled` e `cancelled`
- bumps das PDAs principais

Quando ambos os lados depositam e confirmam, a instrução `settle`:

- envia o token A para o taker
- envia o token B para o maker
- fecha os vaults
- marca o escrow como `settled`

Existe também `cancel`, que devolve os fundos depositados antes de um escrow totalmente confirmado.

## Instruções disponíveis

- `initialize_escrow(escrow_id, maker_amount, taker_amount)`
- `deposit_maker()`
- `deposit_taker()`
- `confirm_maker()`
- `confirm_taker()`
- `settle()`
- `cancel()`

## PDAs usadas

- `escrow`: `["escrow", maker, escrow_id_le]`
- `vault_authority`: `["vault_authority", escrow]`
- `vault_a`: `["vault_a", escrow]`
- `vault_b`: `["vault_b", escrow]`

Os vaults são token accounts PDA controladas por `vault_authority`. Os usuários usam ATAs para receber e enviar tokens no fluxo de teste.

## Estrutura relevante

```text
.
├── Anchor.toml
├── Cargo.toml
├── README.md
├── package.json
├── .env.example
├── programs
│   └── escrow_anchor_demo
│       ├── Cargo.toml
│       └── src
│           └── lib.rs
├── scripts
│   └── deploy-devnet.sh
└── tests
    └── escrow-anchor.ts
```

## Como rodar localmente

### 1. Instalar dependências

```bash
npm install
```

### 2. Configurar a wallet local

```bash
solana config set --keypair ~/.config/solana/id.json
```

### 3. Build

```bash
NO_DNA=1 anchor build
```

### 4. Testes

A suíte principal usa `anchor test` e cobre o caminho feliz:

- initialize
- depósito do maker
- depósito do taker
- confirmação do maker
- confirmação do taker
- settle
- asserts de saldos finais

```bash
NO_DNA=1 anchor test
```

## Como configurar Helius para devnet

Crie um `.env` a partir do exemplo:

```bash
cp .env.example .env
```

Preencha com sua API key:

```dotenv
HELIUS_API_KEY=sua_api_key_real
HELIUS_DEVNET_RPC_URL=https://devnet.helius-rpc.com/?api-key=sua_api_key_real
```

Carregue as variáveis e configure o Solana CLI para usar o endpoint Helius:

```bash
set -a
source .env
set +a
solana config set --url "$HELIUS_DEVNET_RPC_URL"
solana config get
```

## Deploy em devnet

Com a wallet configurada e saldo em devnet:

```bash
solana airdrop 2
NO_DNA=1 anchor build
NO_DNA=1 anchor deploy --provider.cluster "$HELIUS_DEVNET_RPC_URL"
NO_DNA=1 anchor keys list
```

Ou com o script utilitário:

```bash
./scripts/deploy-devnet.sh
```

## Arquivos principais

- Programa: `programs/escrow_anchor_demo/src/lib.rs`
- Testes: `tests/escrow-anchor.ts`
- Configuração Anchor: `Anchor.toml`
- Deploy helper: `scripts/deploy-devnet.sh`

## Critérios do desafio

Este repositório atende ao escopo pedido para o desafio de escrow:

- compila com Anchor
- roda testes com `anchor test`
- usa PDAs com `seeds` e `bump`
- move tokens SPL por CPI
- possui validações de signer, mints, depósitos e confirmações
- funciona em devnet
- usa Helius no fluxo de devnet
- possui README suficiente para outro dev entender o fluxo

## Observações

- O programa usa `anchor_spl::token_interface::transfer_checked`.
- O foco é didático e pequeno, não um protocolo genérico de produção.
- O único passo externo que não acontece dentro deste diretório é publicar o conteúdo em um repositório público no GitHub.
