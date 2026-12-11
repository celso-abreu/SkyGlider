# SkyGlider

Protótipo de mod Native para Minecraft Horizons, gerado e compilado pelo GitHub Actions contra o SDK Nightly de 22/11/2026 (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`), o mais recente que encontrei publicado com SDK.

## Comportamento atual

O item **Asa-delta** aparece na aba criativa **Asas-delta** com ícone próprio e nome em português/inglês. Ele usa a elytra como base de equipamento; por enquanto não tem receita e não ativa o planeio por conta própria.

A mecânica de planeio continua passiva: enquanto o jogador cai rapidamente e se desloca na horizontal, o servidor limita o deslocamento vertical a `-0.12` bloco por movimento. Sem deslocamento horizontal ou em quedas leves, mantém o movimento original.

O mod usa o hook server-authoritative `entity_move`. O cliente não prevê essa alteração de movimento, então correções visuais podem ocorrer; é necessário validar o resultado em jogo. A mecânica é um protótipo, não uma implementação de física nativa completa.

## Build

Este repositório é o projeto Native diretamente: `horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/` e `data/` ficam na raiz, para o instalador do launcher reconhecer a URL do GitHub. Nenhuma ferramenta é instalada neste workspace. O workflow prepara Rust e compila `cargo-horizon-mod` no runner do GitHub Actions, valida este projeto com o SDK fixado acima e publica o `.hmod` como artifact. Há build em push, pull request e acionamento manual.

Para obter o mod, baixe `skyglider.hmod` nos artifacts de uma execução bem-sucedida do workflow **Build Native Mod**.

## Segurança e validação

Native não é sandboxed e executa com os privilégios do jogador. Revise o código antes de instalar e só confie no mod se aceitar esse risco. O CI verifica compilação e empacotamento, mas o mod não foi executado nem validado visualmente dentro do jogo. Nenhuma ferramenta ou SDK é baixado neste workspace.
