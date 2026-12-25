# EffectCraft (VFX Roblox)

O [EffectCraft](https://github.com/storytold/effectcraft) com ferramentas para criar VFX de Roblox:

- Painel **VFX Roblox**: desenhar, testar em 3D, conferir e exportar, com a folha do flipbook ao vivo.
- **10 formas animadas**: corte, impacto, kanji, anel, fumaca, chama, raio, pincelada, linhas e selo.
- **Emissor de Particulas (Roblox)**: os controles do ParticleEmitter, simulados em 3D e em studs.
- **Exportar**: folha de flipbook em PNG 1024, `.rbxmx`, `.luau`, ou a pasta com o efeito completo.
- 3 aulas dentro do app e 3 efeitos prontos para desmontar.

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
