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

**Decision.** Uma worktree está em uso quando algum programa tem a pasta dela como diretório atual, lido de `/proc` no Linux.

**Consequences.** Funciona com qualquer agente, terminal ou editor, sem código para cada um. No Windows a pasta vem do `sysinfo` (ADR-013). Não vê programas de outros usuários.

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

## ADR-013: Windows com a mesma base

**Context.** O tri lia `/proc`, inodes e blocos de disco, que só existem no Linux.

**Decision.** `infra/src/os` junta tudo o que muda entre os sistemas, com um arquivo para cada um e os mesmos nomes nos dois, como no about. No Windows, a pasta de cada processo vem do `sysinfo`, e as informações de arquivo do `winapi-util`; as duas já estavam no `Cargo.lock` por causa do kit. O pacote leva o mesmo binário duas vezes: `tri.exe`, marcado como janela, e `bin/tri.exe`, de terminal.

**Consequences.** Abrir cada arquivo para saber se tem hard link custa caro no Windows, então só os de 64 KB para cima são conferidos. Lá o tamanho é arredondado para 4 KB por arquivo, sem contar compressão do disco. Programas abertos como administrador não aparecem em "Em uso", mas a pasta deles não sai: veja o ADR-014.

## ADR-014: No Windows, quem apaga a pasta é o tri

**Context.** O `git worktree remove` do Windows pode entrar nos atalhos de pasta (junctions) e apagar o que está do outro lado. O pnpm usa junctions no `node_modules`. E, se um arquivo está aberto, a remoção para no meio.

**Decision.** O tri primeiro renomeia a pasta: se algum programa está usando qualquer coisa dentro dela, o Windows recusa e nada é tocado. Depois apaga com a biblioteca padrão do Rust, que remove o atalho sem entrar nele, e só então pede ao git para esquecer a worktree. O `clean` usa o mesmo caminho.

**Consequences.** No Windows o git não faz a segunda conferência de arquivos soltos, então vale a releitura do próprio tri, feita logo antes. Um teste cria os atalhos e confere que o destino fica.

## ADR-015: Instalador em Inno Setup

**Context.** O about já tem um instalador desenhado no próprio script do Inno Setup, no tema do Windows.

**Decision.** Usar o mesmo, com a árvore crescendo na abertura. As telas estão na v2 do mocha. Se o tri está aberto, o instalador fecha a janela; se ele está apagando uma worktree, espera e pergunta. Fechar a janela no meio de uma remoção também não para o trabalho, nos dois sistemas. A tela final avisa quando falta o Git.

**Consequences.** As imagens têm o fundo pintado, porque o Inno troca transparência por preto: mudar a cor pede gerar de novo. `deploy/check.ps1` instala, usa, atualiza e desinstala no CI, com prints. A release só sai com Linux e Windows passando.

## ADR-016: A janela lembra onde estava

**Context.** O GPUI abre a janela com 1536×1095, cortada pelo monitor inteiro. Num Full HD ela ficava atrás da barra de tarefas, e toda vez abria igual.

**Decision.** Fazer como no about: abrir no centro da área útil, com no máximo 90% dela, e guardar tamanho, posição, maximizada e monitor em `frame.json`, meio segundo depois da última mudança. O que não cabe mais, ou ficou num monitor desligado, abre como na primeira vez. O arquivo fica na pasta de dados do sistema e sai junto quando o tri é removido, porque não é trabalho de ninguém.

**Consequences.** É a única coisa que o tri grava fora dos repos. Se não der para gravar, a janela só não lembra. No Wayland o app não escolhe a posição, então volta só o tamanho. Num ambiente tiling quem decide é o compositor.
