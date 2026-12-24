<p align="center"><img src="assets/logo/icon.svg" width="96" alt="Ícone do tri: uma árvore com três galhos, cada um terminando num ponto, como os commits de um grafo do git"></p>

<h1 align="center">tri</h1>

Lista as worktrees do git na máquina e mostra quais dá para apagar. Janela e terminal, para Linux. Em construção.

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

Precisa de `git` 2.38 ou mais novo, `rustup` e `just`.

```sh
just dev          # a janela
just dev ls
just check
just test
```
