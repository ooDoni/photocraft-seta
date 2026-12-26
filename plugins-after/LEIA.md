# Plug-ins do After Effects (.aex) no EffectCraft

`effectcraft-helper-aex` é um programa separado que abre plug-ins `.aex` de verdade e entrega o
resultado ao EffectCraft pelo sistema de ajudantes dele. Um plug-in que trava derruba só este
programa, não o EffectCraft.

Quem imita o After Effects para o plug-in é a biblioteca [aexlo](https://github.com/potistudio/aexlo)
(licença MIT). `aexlo.patch` acrescenta três coisas pequenas a ela: a prévia em resolução menor, a
área que o efeito ocupa fora da camada e os limites dos controles.

No EffectCraft: **Effect ▸ Load After Effects Plug-in (.aex)...**

Conferir um plug-in sem o EffectCraft:

```
effectcraft-helper-aex --testar plugin.aex saida.png "Nome do controle=10"
```

Nenhum plug-in comercial vem aqui, e a ponte não mexe na licença de nenhum.
