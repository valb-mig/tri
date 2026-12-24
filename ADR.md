# Decisões de arquitetura

## ADR-001: Chamar o git instalado

**Context.** O tri precisa ler worktrees, commits e mudanças de repos de todo tipo.

**Decision.** Rodar o `git` da máquina e ler a saída feita para programas. A leitura da lista de worktrees veio do Corvo.

**Consequences.** Vale a configuração e as extensões do usuário. O `git` precisa estar no `PATH`. O `fsmonitor` do repo fica desligado, para que só listar nunca rode um programa que o repo escolheu.

## ADR-002: Na dúvida, não pode apagar

**Context.** Dizer que dá para apagar e errar custa trabalho perdido.

**Decision.** Uma worktree só aparece em "Pode apagar" quando não há arquivo solto e todo commit está em algum remoto ou na main. Squash merge é reconhecido pelo conteúdo: se juntar a worktree à main não muda nada, ela já entrou. Conflito, mudança desfeita ou erro de leitura contam como "Falta commit ou push".

**Consequences.** Um squash merge seguido de outra mudança nas mesmas linhas pode continuar em "Falta commit ou push". O remoto vale pela última busca; `--fetch` atualiza.

## ADR-003: Busca de repos com limite de profundidade

**Context.** Percorrer a pasta do usuário inteira passava por 300 mil pastas e levava mais de 14 s. Parar no primeiro repo esconderia os que ficam dentro de outro.

**Decision.** Dentro de um repo a busca desce 2 níveis, e dentro de uma pasta oculta, 4. Um repo achado recomeça a conta. `node_modules`, `target` e `.cache` ficam fora, e só vale o mesmo disco da pasta do usuário.

**Consequences.** A lista sai em cerca de 2 s, sem guardar cache. Um repo mais fundo que isso não aparece sozinho, mas `tri ls <pasta>` lê direto.

## ADR-004: Em uso é qualquer programa

**Context.** Cada agente de IA guarda as sessões do próprio jeito.

**Decision.** Uma worktree está em uso quando algum programa tem a pasta dela como diretório atual, lido de `/proc`.

**Consequences.** Funciona com qualquer agente, terminal ou editor, sem código para cada um. Só no Linux, e não vê programas de outros usuários.

## ADR-005: A diferença é o que a worktree fez

**Context.** Comparar a worktree com a ponta da main mostra o avanço da main como se a worktree tivesse apagado código.

**Decision.** A diferença sai do ponto em que a worktree se separou da main e vai até os arquivos no disco, com ou sem commit. Se ela já entrou na main, sai do último commit dela, e só sobra o que está solto.

**Consequences.** Uma worktree que já entrou mostra diferença nenhuma, mesmo com a main muito à frente. O quanto a main andou aparece à parte.

## ADR-006: Apagar só o que foi mostrado

**Context.** Entre a lista aparecer e a pessoa confirmar, um agente pode escrever na worktree.

**Decision.** O `rm` lê a worktree de novo depois da confirmação e desiste se arquivos, commits ou ignorados mudaram. Quem apaga é o `git worktree remove`, sem `--force` quando não há arquivo solto, então o git confere mais uma vez. O branch fica por padrão, porque guarda os commits. Com várias worktrees, uma recusa antes da pergunta segura todas.

**Consequences.** Em uso e travada não têm atalho: é preciso fechar o programa ou destravar. O conteúdo de um arquivo ignorado não é comparado, só a lista deles.

## ADR-007: Build é pasta ignorada com nome conhecido

**Context.** O `clean` apaga pastas sem olhar dentro.

**Decision.** Só conta como build uma pasta que o git ignora inteira e que tem um nome da lista em `core/src/build.rs`. Link simbólico fica de fora. O espaço liberado desconta arquivos que também existem em outro lugar por hard link, como no pnpm.

**Consequences.** Uma pasta `build` com arquivo versionado nunca é apagada. Uma ferramenta com outro nome de pasta precisa entrar na lista.

## ADR-008: Textos para quem nunca viu o projeto

**Context.** As primeiras frases usavam nomes criados durante o desenvolvimento, como "só existe aqui" e "main +63", que só faziam sentido para quem participou dele.

**Decision.** Todo texto usa palavras que quem usa git já conhece: commit, push, merge, branch, ignorado. Cada frase diz o que está acontecendo e, quando há o que fazer, mostra o comando.

**Consequences.** A janela e o terminal usam as mesmas frases, em `app/src/words.rs`. Os nomes internos do código continuam curtos e não aparecem para o usuário.

## ADR-009: Janela com GPUI Kit e a aparência do about

**Context.** O tri e o about são do mesmo autor e devem parecer da mesma família. O about já resolveu fontes, cores e a moldura da janela com o `gpui-kit`.

**Decision.** Usar o `gpui-kit` na mesma versão fixa (`=1.1.0`) e copiar do about só a parte usada do tema. O tema segue o do sistema.

**Consequences.** Uma mudança de cor precisa ser feita nos dois. Se a cópia incomodar, o tema vira um crate comum. A primeira compilação do kit demora; `CARGO_BUILD_JOBS=4` evita encher a memória.

## ADR-010: O galho

**Context.** "63 commits atrás" é um número. Numa lista, comparar números de várias worktrees é lento.

**Decision.** Cada worktree tem um desenho: em cima a main, embaixo a worktree. Quanto mais à esquerda ela se separa, mais a main andou. Se volta para a linha de cima, o conteúdo já entrou. Âmbar é o que só existe na máquina, e o círculo tracejado são arquivos sem commit. A distância cresce com a raiz do número, para 5 e 500 commits caberem no mesmo espaço.

**Consequences.** O desenho compara, mas não mede: o número continua escrito ao lado. São no máximo cinco pontos por worktree.

## ADR-011: A janela lê por trás e relê antes de apagar

**Context.** Medir as pastas leva cerca de 2 s, ou mais de 10 s logo depois de ligar a máquina, e a lista envelhece enquanto a janela fica aberta.

**Decision.** A lista aparece assim que o git responde, e os tamanhos entram depois. A janela lê de novo ao voltar para a frente, se a última leitura tem mais de 30 s. O diálogo de apagar lê a worktree ao abrir e outra vez ao confirmar. Para apagar várias, elas são marcadas na própria lista, e uma barra embaixo soma o que será liberado. A que perderia trabalho não pode ser marcada: só sai pela página dela.

**Consequences.** Fechar o diálogo no meio não interrompe o que já foi confirmado. Nada é vigiado em tempo real, então parada a janela não gasta processador.

## ADR-012: Diff lado a lado do kit

**Context.** A primeira versão mostrava as linhas removidas e adicionadas numa coluna só, com código próprio. O `gpui-kit` já tem um componente de diff.

**Decision.** Usar o `Diff` do kit, lado a lado, com as palavras alteradas em destaque e linhas compridas quebradas. Abaixo de 700 px de largura ele volta para uma coluna. As mudanças ocupam a largura toda da página, e o resumo e o tamanho ficam em cima.

**Consequences.** Seleção, cópia e desenho só do que está visível vêm prontos. O componente rola por dentro e precisa de uma altura, estimada pelo número e pelo comprimento das linhas, até 560 px. As cores de sintaxe pedem um recurso extra do kit para cada linguagem e estão desligadas.
