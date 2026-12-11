# SkyGlider

Protótipo de mod Native para Minecraft Horizons, gerado e compilado pelo GitHub Actions contra o SDK Nightly de 22/11/2026 (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`), o mais recente que encontrei publicado com SDK.

## Comportamento atual

Enquanto o jogador está caindo rapidamente e também se desloca na horizontal, o servidor limita o deslocamento vertical a `-0.12` bloco por movimento. Isso cria um planeio passivo; não adiciona item, textura ou receita nesta primeira versão. Sem deslocamento horizontal ou em quedas leves, mantém o movimento original.

O mod usa o hook server-authoritative `entity_move`. O cliente não prevê essa alteração de movimento, então correções visuais podem ocorrer; é necessário validar o resultado em jogo. A mecânica é um protótipo, não uma implementação de física nativa completa.

## Build

Nenhuma ferramenta é instalada neste workspace. `.github/workflows/build-native.yml` prepara Rust e compila `cargo-horizon-mod` apenas no runner do GitHub Actions, gera o template oficial Native com o pin exato informado acima, compila e publica o `.hmod` como artifact. Há build em push, pull request e acionamento manual.

Para obter o mod, baixe `skyglider.hmod` nos artifacts de uma execução bem-sucedida do workflow **Build Native Mod**.

## Segurança e validação

Native não é sandboxed e executa com os privilégios do jogador. Revise o código antes de instalar e só confie no mod se aceitar esse risco. O agente não executou o mod no jogo. O build real fica pendente da execução do GitHub Actions; o repo, por si só, não contém ferramentas ou SDK baixados.
