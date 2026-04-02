Quero que você implemente um projeto Anchor completo, pequeno e didático, chamado `escrow-anchor`, para Solana.

Contexto do desafio:
- O objetivo é demonstrar domínio de Anchor, PDAs, inicialização de contas, movimentação de tokens via CPI e validações corretas.
- O repositório final precisará compilar, rodar testes com `anchor test`, ser deployável na devnet e usar Helius RPC no fluxo de devnet.
- O README deve explicar claramente o programa, instruções, testes e deploy.

O que construir:
1. Um programa Anchor de escrow SPL token ↔ SPL token.
2. Fluxo mínimo desejado:
   - `initialize_escrow`: maker cria o estado do escrow com parâmetros da troca.
   - `deposit_maker`: maker deposita token A em vault PDA.
   - `deposit_taker`: taker deposita token B em vault PDA.
   - `confirm_maker`: maker confirma.
   - `confirm_taker`: taker confirma.
   - `settle`: quando ambos confirmaram e ambos depósitos existirem, o programa libera:
     - token A para o taker
     - token B para o maker
   - opcional: `cancel` antes do settle, devolvendo depósitos já feitos, somente se não estiver settled.
3. Usar PDAs corretamente:
   - PDA do estado do escrow
   - PDA autoridade dos vaults
   - vault ATA/PDA para token A e token B
4. Usar CPI com SPL Token para transferências, preferencialmente com `token_interface::transfer_checked`.
5. Validar corretamente:
   - signer checks
   - contas e owners corretos
   - mints corretas
   - evitar settle antes de ambos depósitos e confirmações
6. Criar erros customizados.
7. Criar pelo menos uma suíte de testes funcional com `anchor test` cobrindo o caminho feliz:
   - initialize
   - depósito maker
   - depósito taker
   - confirmações
   - settle
   - assert dos saldos finais
8. Escrever README completo com:
   - visão geral
   - instruções disponíveis
   - como configurar Helius RPC via `.env`/`solana config`
   - como rodar `anchor build`, `anchor test` e `anchor deploy`
   - local para colar o Program ID da devnet

Decisões de implementação:
- Mantenha o projeto simples e fácil de ler.
- Prefira um único programa Anchor.
- Organize o código para outro dev entender rápido.
- Não usar Surfpool/LiteSVM como principal; manter `anchor test` como suíte principal porque isso é exigência do desafio.
- Pode adicionar script utilitário para deploy/check, se realmente ajudar.

O que eu quero na sua resposta:
1. Criar/editar todos os arquivos necessários do projeto.
2. No final, me mostrar:
   - árvore de arquivos relevante
   - resumo do que foi implementado
   - comandos exatos para build, test e deploy em devnet com Helius
   - qualquer passo manual restante
