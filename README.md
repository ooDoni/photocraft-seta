# EffectCraft (VFX Roblox)

O [EffectCraft](https://github.com/storytold/effectcraft) com ferramentas para criar VFX de Roblox:

- Painel **VFX Roblox**: desenhar, testar em 3D, animar o boneco, conferir e exportar, com a folha do flipbook ao vivo.
- **10 formas animadas**: corte, impacto, kanji, anel, fumaca, chama, raio, pincelada, linhas e selo.
- **9 formas de manga**, brancas e de borda seca: estouro, onda de espinhos, fissura, risco, linhas de foco, mordida,
  tira rasgada, escorrido e lamina. A cor vem da particula, entao a mesma folha serve para tudo.
- **Emissor de Particulas (Roblox)**: os controles do ParticleEmitter, simulados em 3D e em studs,
  incluindo a beta Detail, Warp e AlphaErosion.
- **Rigs R6 e R15** no palco, com as medidas do Roblox. **Importar Animacao** le `.rbxm`, `.rbxmx` e `.rbxl`
  e usa os eventos da animacao para disparar os emissores.
- **Beam (Roblox)**: desenhe deitado, vire Beam reto ou em arco e arraste as pontas e a curva no visor.
  Mesma conta do Studio (curva, largura, TextureMode, TextureSpeed, FaceCamera). Sai com a imagem ja virada,
  os 2 Attachments e o Beam. 6 faixas prontas: energia, raio, corte, nevoa, nucleo e fios.
- **Bonecos de verdade**: as malhas do Roblox Studio instalado no seu computador (nada delas vem neste repositorio).
- **Receber do Studio**: personagem, animacao, particulas e Beams pelo mesmo plug-in que manda para o Blender.
- **Tela dividida 2D e 3D**: a textura de um lado, a cena do outro, no mesmo instante do golpe.
- **Navegacao do Blender** nas cenas de VFX: botao do meio gira, Shift + meio anda, a roda aproxima
  (Preferencias > General > Blender Navigation desliga). As outras composicoes ficam como no After Effects.
- **Mandar para o Studio**: um clique leva o efeito para o place aberto. O app instala um plug-in local no Studio
  (`EffectCraftVFX.lua`), que sobe as imagens e a animacao na sua conta e monta tudo com os ids no lugar.
  Precisa ligar no Studio "Allow Local Plugins To Create Assets". A mesma imagem nao sobe duas vezes.
- **Exportar**: folha de flipbook em PNG 1024, `.rbxmx`, `.luau`, a pasta com o efeito completo
  ou o **Module do golpe** (tempos, eventos, texturas e emissores).
- **22 pecas e 14 efeitos inteiros prontos**: fogo de tinta (nasce branco, queima e morre preto), impacto de manga, mordida, soco no chao, explosao, corte pesado, laser, raio do ceu, invocacao, arrancada...
  Um clique monta a cena com camadas editaveis; `roblox.receita` monta por comando, com cor, tempo e pecas a escolher.
- **Todos os quadros**: folha com o golpe inteiro no visor, e papel vegetal com os quadros vizinhos.
- **Esticar a cena toda** (mais rapida ou mais lenta, com keyframes, vidas e velocidades juntos), **conferir o peso**
  (particulas, texturas e Beams) e **exportar em todas as paletas** de uma vez.
- **46 presets de VFX** (Impacto, Energia, Cores de Poder, Entrar e Sair), feitos do zero.
- **Presets `.ffx` do After Effects** em Animation > Apply Animation Preset, ou na pasta `Documentos/EffectCraft/Presets`
  (com subpastas). **Templates `.mogrt`** em File > Import.
- **`.aep`, `.mogrt` e `.ffx` mais completos**: mais de 140 efeitos do After que antes chegavam sem desenhar agora
  entram pelo nome dos parametros; o relatorio diz quais, porque a conta de cada um nao foi conferida com o original.
- **Camada como material 3D**: em Material Options, Texture poe uma composicao em cubo, esfera, plano, anel, cone,
  cilindro ou modelo importado; Tile e Offset repetem e fazem correr. Cone e cilindro podem abrir as pontas.
- **Pedir por conversa**: Copiar o guia, colar no Claude com o pedido, colar a resposta e clicar em Montar.
- **Agilizar**: Trocar Paleta (12 elementos), Sortear Variacao, Mudar a Vida, Importar Flipbook, Impact Frames no Golpe.
- **51 aulas do zero**, dentro do app: 21 desenhos, 14 efeitos inteiros e 16 projetos, comecando da tela vazia e so com as
  ferramentas do After. Uma janelinha acende onde clicar, mostra o que deve aparecer, marca cada numero quando ele esta
  certo e, se quiser, faz o passo no seu lugar. Painel VFX Roblox > Aulas.
- **Minhas aulas**: abra um arquivo `.aula` e ele vira um passo a passo no painel, separado das aulas do app. Fica so no seu
  computador e sobrevive as atualizacoes. Uma aula so desenha e monta a cena: nao salva, nao exporta e nao roda script.
- **Lamina**: o corte de um M1 puxado pela espada, com a cabeca correndo, a cauda atrasada e o rasgo no fim. Sai em duas
  folhas, o corte claro e a tinta escura de tras.
- **Particula e Beam com as contas do Studio**, medidas com fotos: a raiz do Brightness, o lado da imagem em VelocityParallel e
  VelocityPerpendicular, o sentido do Rotation e o LightEmission negativo. Projeto antigo abre com a mesma imagem de antes.
- **Contorno de Energia** (fio aceso em volta de texto, forma ou mascara, com ruido e tremor) e **Brilho Profundo**
  (luz com a queda de uma luz de verdade, com raio, exposicao, limiar, gama, proporcao, aberracao, tinta e tirar o fundo
  preto), feitos do zero: o que o pessoal costuma buscar em plug-ins pagos.
- **Kit de katana**: tres projetos inteiros, Swing, Parry e Critico com o kanji.
- **Efeitos iguais aos do After Effects 2026**: medidos no After 26.0 de verdade, em mais de 4 mil imagens, um valor
  mudado por vez. Na rodada de 2936, 2136 saem iguais (menos de 1 em 255 de diferenca) e 2583 ficam abaixo de 3; na
  sexta rodada, feita so com os casos dificeis e os sorteios da Adobe, 162 de 1174. O Noise Alpha e a ordem do Block Dissolve
  ja usam os numeros sorteados do After. Scripts e expressoes aceitam tambem
  os nomes de controle do After que diferem dos nossos (Noise Type, Contextual Control...). Nomes,
  padroes, limites e a ordem dos menus sao os do 26.0. Fractal Noise, Turbulent Displace, Cell Pattern, as particulas
  do CC Particle World, CC Pixel Polly, CC Ball Action, CC Star Burst e CC Scatterize usam os mesmos numeros sorteados
  do After. O Shatter quebra, voa e gira como no After.
- **Busca (Ctrl+Shift+Espaco)** acha o efeito por qualquer nome, tambem o do plug-in que ele substitui.
- **Plug-ins do After (.aex)**, experimental: Effect > Load After Effects Plug-in (.aex)... Um programa separado abre o
  plug-in de verdade; se ele travar, o EffectCraft continua aberto. Ver `plugins-after/LEIA.md`.
- Mais 6 aulas de conceito e 11 efeitos prontos para desmontar.

O resto funciona como o After Effects. Alem do Roblox, este branch completa o que faltava:
efeitos Contour Paint e De-esser, Polar Coordinates no mesmo sentido do After, compressao de PNG e recentes no Quick Apply.

Este branch e separado do `main`, que continua sendo o PhotoCraft (Seta).

## Instalar / atualizar

Baixe o `INSTALAR-EFFECTCRAFT.bat` da Release mais nova com nome `effectcraft-v...` e de dois cliques.
Ele baixa o programa e cria o atalho **EffectCraft (VFX)** na Area de Trabalho.
Fica ao lado do EffectCraft oficial, sem substituir.

## Como funciona

- `vfx-roblox.patch`: as mudancas, aplicadas sobre o EffectCraft `v0.27.1`
  (`7433b23e9f4ece53980562fef60f70aad2bc90f5`).
- `plugins-after/`: a ponte dos plug-ins `.aex`, sobre a biblioteca livre aexlo (MIT).
- `.github/workflows/effectcraft.yml`: a cada mudanca aqui, o GitHub compila para Windows e publica a Release.

O app nao fala com o Roblox: grava arquivos ou, so quando voce clica em Mandar para o Studio, entrega o efeito
ao plug-in no seu computador, e quem sobe e o Studio, na conta em que voce esta. Ao receber um personagem do Studio
e no botao Buscar as malhas, ele baixa as malhas publicas que faltam.

O EffectCraft e licenciado sob MIT ou Apache-2.0; as mudancas deste branch tambem.
Os tracos dos kanji vem da fonte Yuji Boku (SIL Open Font License 1.1).
