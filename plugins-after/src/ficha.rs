//! A ficha de um plug-in: o que ele declara (nome, categoria, controles), traduzido para o
//! EffectCraft.

use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use aexlo::{Host, OutFlags, ParamKind, ParamValue, Pipl, PluginInstance};
use effectcraft_effects::plugin::{PluginManifest, PluginParam, PluginParamKind};
use serde::{Deserialize, Serialize};

/// Quanto um plug-in pode demorar para se apresentar (alguns abrem a janela da licença).
const ESPERA: Duration = Duration::from_secs(180);
/// Lado da imagem usada só para ler os controles; os pontos padrão viram frações dela.
const LADO: u32 = 1000;
/// Marca a linha da ficha na saída do outro processo (o plug-in pode escrever coisas dele).
const MARCA: &str = "@@ficha ";
/// O controle que abre a janela de opções do plug-in.
pub const OPCOES: &str = "opcoes";

/// Um controle do EffectCraft ligado ao controle `indice` do plug-in.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Liga {
    pub id: String,
    pub indice: usize,
    /// É um botão: ligar a caixinha aperta.
    pub botao: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ficha {
    pub manifest: PluginManifest,
    pub liga: Vec<Liga>,
    /// O efeito desenha fora da camada (brilhos, sombras, desfoques).
    pub cresce: bool,
}

/// Um id que o EffectCraft aceita.
fn id_limpo(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' }).collect();
    t.trim_matches('_').to_string()
}

pub fn de(caminho: &Path) -> Result<Ficha, String> {
    let pipl = Pipl::read(caminho).ok().flatten();
    if let Some(p) = &pipl
        && p.kind().is_some_and(|k| !k.eq_ignore_ascii_case("efkt"))
    {
        return Err("não é um efeito (é outro tipo de plug-in do After, como importador ou painel)".into());
    }
    let mut fx = Host::get().loader(caminho).size(LADO, LADO).load().map_err(|e| e.to_string())?;
    let arquivo = caminho.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let nome = pipl.as_ref().and_then(|p| p.name()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| arquivo.clone());
    let categoria = pipl.as_ref().and_then(|p| p.category()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Plug-ins do After".into());
    let match_name = pipl.as_ref().and_then(|p| p.match_name()).filter(|n| !n.trim().is_empty()).unwrap_or(arquivo);
    let (params, liga) = controles(&mut fx);
    let sobre = fx.about().unwrap_or_default();
    let manifest = PluginManifest {
        api: 2,
        id: format!("aex.{}", id_limpo(&match_name)),
        name: nome.trim().into(),
        category: categoria.trim().into(),
        version: fx.version().to_string(),
        author: String::new(),
        description: sobre.trim().into(),
        params,
    };
    manifest.validate()?;
    let cresce = fx.out_flags().contains(OutFlags::I_EXPAND_BUFFER) || fx.supports_smart_render();
    Ok(Ficha { manifest, liga, cresce })
}

fn controles(fx: &mut PluginInstance) -> (Vec<PluginParam>, Vec<Liga>) {
    let (mut params, mut liga, mut grupos) = (vec![], vec![], Vec::<String>::new());
    if fx.has_options_button() {
        let nome = fx.options_button_name().unwrap_or("Opções do plug-in").to_string();
        params.push(PluginParam {
            id: OPCOES.into(),
            name: format!("{nome} (ligue para abrir)"),
            group: String::new(),
            kind: PluginParamKind::Checkbox { default: false },
        });
    }
    for i in 1..fx.param_count() {
        let Some(tipo) = fx.param_kind(i) else { continue };
        let nome = fx.param_name(i).unwrap_or_default().trim().to_string();
        match tipo {
            ParamKind::GroupStart => {
                grupos.push(if nome.is_empty() { "Grupo".into() } else { nome.replace('/', "-") });
                continue;
            }
            ParamKind::GroupEnd => {
                grupos.pop();
                continue;
            }
            _ => {}
        }
        if fx.param_hidden(i) && !matches!(tipo, ParamKind::Button) {
            continue;
        }
        let Some(kind) = controle(fx, i, tipo) else { continue };
        let id = format!("p{i:04}");
        let botao = tipo == ParamKind::Button;
        let nome = match (botao, fx.param_button_label(i)) {
            (true, Some(l)) if nome.is_empty() => format!("{l} (ligue para apertar)"),
            (true, _) => format!("{nome} (ligue para apertar)"),
            _ if nome.is_empty() => format!("Controle {i}"),
            _ => nome,
        };
        params.push(PluginParam { id: id.clone(), name: nome, group: grupos.join("/"), kind });
        liga.push(Liga { id, indice: i, botao });
    }
    (params, liga)
}

/// O controle `i` no formato do EffectCraft; `None` para o que não tem valor que a gente mostre.
fn controle(fx: &PluginInstance, i: usize, tipo: ParamKind) -> Option<PluginParamKind> {
    if tipo == ParamKind::Layer {
        return Some(PluginParamKind::Layer);
    }
    if tipo == ParamKind::Button {
        return Some(PluginParamKind::Checkbox { default: false });
    }
    let regua = |v: f64, casas: u8, inteiro: bool| {
        let v = if v.is_finite() { v } else { 0.0 };
        let (a, b) = fx.param_slider_range(i).filter(|(a, b)| a.is_finite() && b.is_finite() && a < b).unwrap_or((v.min(0.0), v.max(100.0)));
        let (lo, hi) = fx.param_valid_range(i).filter(|(a, b)| a.is_finite() && b.is_finite() && a < b).unwrap_or((a.min(-30000.0), b.max(30000.0)));
        let (lo, hi) = (lo.min(v), hi.max(v));
        let (a, b) = (a.max(lo), b.min(hi));
        PluginParamKind::Slider { default: v, min: lo, max: hi, slider_min: Some(a.min(b)), slider_max: Some(b.max(a)), decimals: casas, integer: inteiro }
    };
    Some(match fx.get_param(i)? {
        ParamValue::Float(v) => regua(v, 2, false),
        ParamValue::Fixed(v) => regua(f64::from(v), 2, false),
        ParamValue::Slider(v) => regua(f64::from(v), 0, true),
        ParamValue::Checkbox(b) => PluginParamKind::Checkbox { default: b },
        ParamValue::Popup(n) => {
            // "(-" é a linha que separa grupos no menu do After, e "(" apaga um item: os lugares
            // continuam contando.
            let limpa = |(k, o): (usize, String)| if o.trim() == "(-" { "─".repeat(3 + k) } else { o.trim_start_matches('(').to_string() };
            let options: Vec<String> = fx.param_choices(i)?.into_iter().enumerate().map(limpa).collect();
            let default = u32::try_from(n - 1).unwrap_or(0).min(options.len().saturating_sub(1) as u32);
            PluginParamKind::Popup { options, default }
        }
        ParamValue::Angle(a) => PluginParamKind::Angle { default: f64::from(a) },
        ParamValue::Point { x, y } => PluginParamKind::Point { default: [f64::from(x) / f64::from(LADO), f64::from(y) / f64::from(LADO)] },
        ParamValue::Point3D { x, y, z } => PluginParamKind::Point3 { default: [x, y, z] },
        ParamValue::Color { red, green, blue, .. } => {
            PluginParamKind::Color { default: [f64::from(red) / 255.0, f64::from(green) / 255.0, f64::from(blue) / 255.0, 1.0] }
        }
        // Escolha de máscara: ainda não há como mandar as máscaras para o plug-in.
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_aceitos_pelo_effectcraft() {
        for (de, para) in [("ADBE SDK_Noise", "ADBE_SDK_Noise"), ("PE Deep Glow 2", "PE_Deep_Glow_2"), (" ação! ", "a__o")] {
            assert_eq!(id_limpo(de), para);
        }
    }
}

/// `--descrever`: a ficha numa linha marcada, para o processo que pediu.
pub fn imprime(caminho: &Path) -> Result<(), String> {
    let f = de(caminho)?;
    println!("\n{MARCA}{}", serde_json::to_string(&f).map_err(|e| e.to_string())?);
    Ok(())
}

/// Lê a ficha num processo à parte: um plug-in que quebra ao abrir vira um erro só dele.
pub fn em_outro_processo(caminho: &Path) -> Result<Ficha, String> {
    let mut filho = crate::comando()?
        .arg("--descrever")
        .arg(caminho)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let le = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut v = vec![];
            let _ = r.read_to_end(&mut v);
            String::from_utf8_lossy(&v).into_owned()
        })
    };
    let (Some(so), Some(se)) = (filho.stdout.take(), filho.stderr.take()) else { return Err("sem saída do processo".into()) };
    let (saida, erro) = (le(Box::new(so)), le(Box::new(se)));
    let inicio = Instant::now();
    let fim = loop {
        match filho.try_wait().map_err(|e| e.to_string())? {
            Some(s) => break s,
            None if inicio.elapsed() > ESPERA => {
                let _ = filho.kill();
                let _ = filho.wait();
                return Err(format!("não respondeu em {} segundos", ESPERA.as_secs()));
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    };
    let (saida, erro) = (saida.join().unwrap_or_default(), erro.join().unwrap_or_default());
    match saida.lines().find_map(|l| l.strip_prefix(MARCA)) {
        Some(j) => serde_json::from_str(j).map_err(|e| format!("ficha ilegível: {e}")),
        None => {
            let ultimo = erro.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
            Err(if ultimo.is_empty() { format!("o plug-in quebrou ao abrir ({fim})") } else { ultimo.trim_start_matches("effectcraft-helper-aex: ").into() })
        }
    }
}
