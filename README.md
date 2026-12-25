# EffectCraft (VFX Roblox)

O [EffectCraft](https://github.com/storytold/effectcraft) com ferramentas para criar VFX de Roblox:

- Painel **VFX Roblox**: desenhar, testar em 3D, animar o boneco, conferir e exportar, com a folha do flipbook ao vivo.
- **10 formas animadas**: corte, impacto, kanji, anel, fumaca, chama, raio, pincelada, linhas e selo.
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
- **Agilizar**: Trocar Paleta (12 elementos), Sortear Variacao, Mudar a Vida, Importar Flipbook, Impact Frames no Golpe.
- 5 aulas dentro do app e 11 efeitos prontos para desmontar.

O resto funciona como o After Effects. Alem do Roblox, este branch completa o que faltava:
efeitos Contour Paint e De-esser, Polar Coordinates no mesmo sentido do After, compressao de PNG e recentes no Quick Apply.

Este branch e separado do `main`, que continua sendo o PhotoCraft (Seta).

## Instalar / atualizar

Baixe o `INSTALAR-EFFECTCRAFT.bat` da Release mais nova com nome `effectcraft-v...` e de dois cliques.
Ele baixa o programa e cria o atalho **EffectCraft (VFX)** na Area de Trabalho.
Fica ao lado do EffectCraft oficial, sem substituir.

## Como funciona

- `vfx-roblox.patch`: as mudancas, aplicadas sobre o EffectCraft `v0.27.0-rc.1`
  (`13b21e95673db37e5d3dd256c9efafa89db4f28b`).
- `.github/workflows/effectcraft.yml`: a cada mudanca aqui, o GitHub compila para Windows e publica a Release.

O app nao fala com o Roblox: grava arquivos ou, so quando voce clica em Mandar para o Studio, entrega o efeito
ao plug-in no seu computador, e quem sobe e o Studio, na conta em que voce esta. Ao receber um personagem do Studio
e no botao Buscar as malhas, ele baixa as malhas publicas que faltam.

O EffectCraft e licenciado sob MIT ou Apache-2.0; as mudancas deste branch tambem.
Os tracos dos kanji vem da fonte Yuji Boku (SIL Open Font License 1.1).
