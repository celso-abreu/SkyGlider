# SkyGlider

Protótipo de mod Native para Minecraft Horizons, gerado e compilado pelo GitHub Actions contra o Nightly mais recente disponível no momento da execução.

## Comportamento atual

Enquanto o jogador está caindo rapidamente e também se desloca na horizontal, o servidor limita o deslocamento vertical a `-0.12` bloco por movimento. Isso cria um planeio passivo; não adiciona item, textura ou receita nesta primeira versão. Sem deslocamento horizontal ou em quedas leves, mantém o movimento original.

O mod usa o hook server-authoritative `entity_move`. O cliente não prevê essa alteração de movimento, então correções visuais podem ocorrer; é necessário validar o resultado em jogo. A mecânica é um protótipo, não uma implementação de física nativa completa.

## Build

Nenhuma ferramenta é instalada neste workspace. `.github/workflows/build-native.yml` prepara Rust e `cargo-horizon-mod` apenas no runner do GitHub Actions, gera o template oficial Native com `--horizon nightly`, compila e publica o `.hmod` como artifact. Há build em push, pull request, acionamento manual e diariamente para acompanhar o Nightly.

Para obter o mod, baixe `skyglider.hmod` nos artifacts de uma execução bem-sucedida do workflow **Build Native Mod**.

## Segurança e validação

Native não é sandboxed e executa com os privilégios do jogador. Revise o código antes de instalar e só confie no mod se aceitar esse risco. O agente não executou o mod no jogo. O build real fica pendente da execução do GitHub Actions; o repo, por si só, não contém ferramentas ou SDK baixados.
