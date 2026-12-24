<p align="center"><img src="assets/logo/icon.svg" width="96" alt="Ícone do tri: uma árvore com três galhos, cada um terminando num ponto, como os commits de um grafo do git"></p>

<h1 align="center">tri</h1>

<p align="center">Lista as worktrees do git na máquina e mostra quais dá para apagar sem perder trabalho. Para quem abre uma worktree por tarefa, ou deixa agentes de IA abrirem, e depois não sabe mais o que tem em cada uma. Janela e terminal, para Linux.</p>

<p align="center"><img src="docs/images/list.png" width="820" alt="A lista: quatro worktrees que podem ser apagadas, duas delas marcadas, e a barra embaixo dizendo que isso libera 1,4 GB"></p>

## O que faz

- **Separa o que pode ir.** Uma worktree só aparece em "Pode apagar" quando todo o código está na main ou no remoto, mesmo que tenha entrado por squash.
- **Mostra o atraso.** Quanto a main andou desde que ela se separou, num desenho e em número.
- **Mostra o que mudou.** Arquivos com diff lado a lado, commits com e sem push, e os arquivos ignorados pelo git, que não têm cópia no repositório.
- **Libera espaço.** Apaga várias de uma vez, ou só pastas como `target` e `node_modules`, mantendo o código.
- **Não perde trabalho.** Lê a worktree de novo antes de apagar e desiste se algo mudou. Worktree em uso ou travada nunca sai, e o branch fica.

<p align="center"><img src="docs/images/diff.png" width="820" alt="Uma worktree aberta, com o diff de um arquivo lado a lado"></p>

## Instalar

Requisitos: Linux x86_64, `git` 2.38 ou mais novo e driver Vulkan. Para compilar, `rustup` e `just`.

```sh
git clone https://github.com/valb-mig/tri
cd tri
just install
```

Instala em `~/.local`, sem root, com a entrada no menu do sistema. Rodar de novo atualiza. Para remover, apague `~/.local/bin/tri`, `~/.local/share/applications/tri.desktop` e `~/.local/share/icons/hicolor/scalable/apps/io.github.valb-mig.tri.svg`. O tri não guarda nada fora disso.

## No terminal

```sh
tri               # abre a janela
tri ls            # todas, separando as que dá para apagar
tri ls corvo      # só de um repo, pelo nome ou por uma pasta
tri ls --fetch    # roda git fetch antes de comparar
tri ls --json     # para scripts

tri show corvo-threads                  # mudanças, commits, tamanho e arquivos ignorados
tri show loja/ajuste                    # repo/nome, quando há duas com o mesmo nome
tri show .                              # a worktree desta pasta
tri show corvo-threads --diff           # o diff
tri show corvo-threads --diff README.md # só de um arquivo

tri clean corvo-threads     # apaga pastas que dá para gerar de novo, como target e node_modules
tri rm ajuste outra         # apaga worktrees; o branch fica
tri rm ajuste --branch      # apaga também o branch local, se não tiver commit sem push
tri rm ajuste --lose        # apaga mesmo perdendo arquivo sem commit
```

| Grupo | O que quer dizer |
| --- | --- |
| Pode apagar | Todo o código está na main ou em algum remoto |
| Falta commit ou push | Tem arquivo sem commit ou commit sem push |
| Em uso | Algum programa está aberto dentro dela |
| Pasta não existe mais | A pasta foi apagada e só sobrou o registro no git |

Arquivos que o git ignora, como um `.env`, não têm cópia no repositório e são apagados junto com a worktree. O `ls` marca essas worktrees com `*`, e o `show` lista os arquivos.

`rm` e `clean` mostram o que vai ser apagado e pedem confirmação; `--yes` pula a pergunta. Antes de apagar, o tri lê a worktree de novo e desiste se algo mudou. Worktree em uso ou travada nunca sai, nem com `--lose`.

Na janela, `Ctrl R` lê o disco de novo, `Esc` volta para a lista e `Ctrl B` esconde a lateral.

## Desenvolvimento

```sh
just dev          # a janela
just dev ls
just check
just test
```

A primeira compilação da janela demora. Com pouca memória, `CARGO_BUILD_JOBS=4 just build` ajuda. As decisões do projeto estão no [ADR.md](ADR.md).

## Licença

[MIT](LICENSE). As fontes Schibsted Grotesk e JetBrains Mono têm licença OFL, em `assets/fonts/`.
