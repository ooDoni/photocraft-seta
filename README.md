# EffectCraft (VFX Roblox)

O [EffectCraft](https://github.com/storytold/effectcraft) com ferramentas para criar VFX de Roblox:

- Painel **VFX Roblox**: desenhar, testar em 3D, animar o boneco, conferir e exportar, com a folha do flipbook ao vivo.
- **10 formas animadas**: corte, impacto, kanji, anel, fumaca, chama, raio, pincelada, linhas e selo.
- **Emissor de Particulas (Roblox)**: os controles do ParticleEmitter, simulados em 3D e em studs,
  incluindo a beta Detail, Warp e AlphaErosion.
- **Rigs R6 e R15** no palco, com as medidas do Roblox. **Importar Animacao** le `.rbxm`, `.rbxmx` e `.rbxl`
  e usa os eventos da animacao para disparar os emissores.
- **Tela dividida 2D e 3D**: a textura de um lado, a cena do outro, no mesmo instante do golpe.
- **Navegacao do Blender** nas cenas de VFX: botao do meio gira, Shift + meio anda, a roda aproxima
  (Preferencias > General > Blender Navigation desliga). As outras composicoes ficam como no After Effects.
- **Exportar**: folha de flipbook em PNG 1024, `.rbxmx`, `.luau`, a pasta com o efeito completo
  ou o **Module do golpe** (tempos, eventos, texturas e emissores).
- **Agilizar**: Trocar Paleta (12 elementos), Sortear Variacao, Mudar a Vida, Importar Flipbook, Impact Frames no Golpe.
- 4 aulas dentro do app e 11 efeitos prontos para desmontar.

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

Nenhum comando envia nada ao Roblox: o app so grava arquivos.

O EffectCraft e licenciado sob MIT ou Apache-2.0; as mudancas deste branch tambem.
Os tracos dos kanji vem da fonte Yuji Boku (SIL Open Font License 1.1).
