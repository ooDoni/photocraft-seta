//! `--testar`: aplica o plug-in numa imagem simples, sem o EffectCraft, e grava um PNG.

use std::path::Path;

use effectcraft_effects::plugin::{EffectPlugin, PluginFrame, PluginParamKind, PluginParams};

use crate::{aex::Aex, ficha};

const W: u32 = 480;
const H: u32 = 270;

/// Um disco laranja e uma barra branca sobre transparente, com borda suave.
fn imagem() -> Vec<[f32; 4]> {
    let mut v = Vec::with_capacity((W * H) as usize);
    for y in 0..H {
        for x in 0..W {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let disco = (60.5 - ((x - 160.0).powi(2) + (y - 135.0).powi(2)).sqrt()).clamp(0.0, 1.0);
            let barra = (80.5 - (x - 330.0).abs()).clamp(0.0, 1.0) * (12.5 - (y - 135.0).abs()).clamp(0.0, 1.0);
            v.push([disco + barra, disco * 0.5 + barra, disco * 0.1 + barra, (disco + barra).min(1.0)]);
        }
    }
    v
}

/// Os valores dos controles, na ordem da ficha; `mudar` traz `nome=valor`.
fn valores(e: &Aex, mudar: &[&str]) -> Result<Vec<f64>, String> {
    let mut v = vec![];
    for p in &e.manifest().params {
        let novo = mudar.iter().filter_map(|m| m.split_once('=')).find(|(n, _)| *n == p.name || *n == p.id).map(|(_, x)| x);
        let numeros: Option<Vec<f64>> = novo.map(|x| x.split(',').map(|n| n.trim().parse::<f64>().map_err(|_| format!("valor ruim para {}: {x}", p.name))).collect::<Result<_, _>>()).transpose()?;
        let padrao = match &p.kind {
            PluginParamKind::Slider { default, .. } | PluginParamKind::Angle { default } => vec![*default],
            PluginParamKind::Checkbox { default } => vec![f64::from(u8::from(*default))],
            PluginParamKind::Popup { default, .. } => vec![f64::from(*default)],
            PluginParamKind::Point { default } => vec![default[0] * f64::from(W), default[1] * f64::from(H)],
            PluginParamKind::Point3 { default } => default.to_vec(),
            PluginParamKind::Color { default } => default.to_vec(),
            PluginParamKind::Layer => vec![-1.0],
            _ => vec![],
        };
        v.extend(match numeros {
            Some(n) if n.len() == padrao.len() => n,
            Some(_) => return Err(format!("{} leva {} número(s)", p.name, padrao.len())),
            None => padrao,
        });
    }
    Ok(v)
}

pub fn testa(caminho: &Path, saida: &Path, mudar: &[&str]) -> Result<(), String> {
    let f = ficha::em_outro_processo(caminho)?;
    let e = Aex::new(caminho.to_path_buf(), f);
    let m = e.manifest();
    println!("{} ({}) {}", m.name, m.category, m.version);
    for p in &m.params {
        println!("  {:<8} {}{} {:?}", p.id, if p.group.is_empty() { String::new() } else { format!("{} / ", p.group) }, p.name, p.kind);
    }
    let flat = valores(&e, mudar)?;
    let params = PluginParams { manifest: m, flat: &flat, texts: &[] };
    let borda = e.padding(&params, 0.0, 1.0, [f64::from(W), f64::from(H)], 1);
    let antes = imagem();
    let mut pixels = antes.clone();
    let mut quadro = PluginFrame { width: W, height: H, pixels: &mut pixels, scale: 1.0, origin: [0.0; 2], layer_size: [f64::from(W), f64::from(H)] };
    e.render(&mut quadro, &params, 0.0)?;
    let mudou = pixels.iter().zip(&antes).filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| (x - y).abs() > 0.004)).count();
    println!("borda pedida: {borda} px; pixels que mudaram: {mudou} de {}", antes.len());
    let bytes: Vec<u8> = pixels
        .iter()
        .flat_map(|&[r, g, b, a]| {
            let k = if a > 1e-6 { 1.0 / a } else { 0.0 };
            [r * k, g * k, b * k, a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        })
        .collect();
    let arq = std::fs::File::create(saida).map_err(|e| format!("{}: {e}", saida.display()))?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(arq), W, H);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut w| w.write_image_data(&bytes)).map_err(|e| e.to_string())
}
