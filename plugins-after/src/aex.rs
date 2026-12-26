//! Um plug-in aberto, renderizando para o EffectCraft.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use aexlo::{Depth8, Depth16, Depth32, Host, Layer, ParamKind, ParamValue, Pixel, PixelDepth, PixelDepthKind, PluginInstance, Time};
use effectcraft_effects::plugin::{EffectPlugin, PluginFrame, PluginHost, PluginManifest, PluginParamKind, PluginParams};

use crate::ficha::{Ficha, OPCOES};

/// Quantas cópias de plug-in ficam abertas; a mais antiga fecha quando passa disso.
const MAX_VIVOS: usize = 24;
/// O máximo de borda pedida para brilhos que saem da camada, em pixels.
const MAX_BORDA: i32 = 2048;

/// Uma cópia aberta do plug-in, para um efeito aplicado (guarda a memória dele entre os quadros).
struct Vivo {
    fx: PluginInstance,
    /// Como estava cada botão, para apertar só quando a caixinha é ligada.
    botoes: HashMap<String, bool>,
    uso: u64,
}

thread_local! {
    /// O After usa cada plug-in sempre da mesma linha de execução; o ajudante só tem uma.
    static VIVOS: RefCell<HashMap<(PathBuf, u64), Vivo>> = RefCell::new(HashMap::new());
    static RELOGIO: RefCell<u64> = const { RefCell::new(0) };
}

/// Fecha todas as cópias abertas (antes de o programa terminar).
pub fn fecha_tudo() {
    let todos = VIVOS.with_borrow_mut(std::mem::take);
    drop(todos);
}

/// O efeito `instancia` saiu do projeto.
pub fn esquece(instancia: u64) {
    let saiu: Vec<Vivo> = VIVOS.with_borrow_mut(|v| {
        let chaves: Vec<_> = v.keys().filter(|k| k.1 == instancia).cloned().collect();
        chaves.iter().filter_map(|k| v.remove(k)).collect()
    });
    drop(saiu);
}

pub struct Aex {
    caminho: PathBuf,
    ficha: Ficha,
}

/// O que um quadro manda para o plug-in.
struct Pedido<'a> {
    w: u32,
    h: u32,
    pixels: &'a [[f32; 4]],
    /// Pixels da imagem por pixel da camada (prévia em meia resolução = 0,5).
    escala: f64,
    tempo: f64,
    quadros: f64,
    camadas: Vec<(usize, Option<Vec<[f32; 4]>>)>,
}

/// Do formato do EffectCraft (cor já multiplicada pela transparência) para o do After (cor pura).
fn para_o_after<D: PixelDepth>(px: &[[f32; 4]]) -> Vec<Pixel<D>> {
    px.iter()
        .map(|&[r, g, b, a]| {
            let k = if a > 1e-6 { 1.0 / a } else { 0.0 };
            Pixel::from_rgba([D::from_unit(r * k), D::from_unit(g * k), D::from_unit(b * k), D::from_unit(a)])
        })
        .collect()
}

fn do_after<D: PixelDepth>(px: &[Pixel<D>], out: &mut [[f32; 4]]) {
    for (o, p) in out.iter_mut().zip(px) {
        let a = D::to_unit(p.alpha);
        let c = [D::to_unit(p.red) * a, D::to_unit(p.green) * a, D::to_unit(p.blue) * a, a];
        *o = if c.iter().all(|v| v.is_finite()) { c } else { [0.0; 4] };
    }
}

fn profundidade(fx: &PluginInstance) -> PixelDepthKind {
    [PixelDepthKind::F32, PixelDepthKind::U16].into_iter().find(|d| fx.supports_depth(*d)).unwrap_or(PixelDepthKind::U8)
}

fn erro(e: aexlo::AexloError) -> String {
    e.to_string()
}

impl Vivo {
    fn abre(caminho: &Path, w: u32, h: u32) -> Result<Vivo, String> {
        let fx = Host::get().loader(caminho).size(w.max(1), h.max(1)).load().map_err(erro)?;
        Ok(Vivo { fx, botoes: HashMap::new(), uso: 0 })
    }

    fn entrada<D: PixelDepth>(&mut self, p: &Pedido) -> Result<(), String> {
        let camada = Layer::<D>::new(p.w, p.h, para_o_after::<D>(p.pixels)).map_err(|e| e.to_string())?;
        self.fx.set_input_layer(camada);
        self.fx.set_render_size(p.w, p.h);
        self.fx.set_preview_scale(p.escala);
        for (i, px) in &p.camadas {
            let camada = match px {
                Some(px) if px.len() == p.w as usize * p.h as usize => {
                    Some(Layer::<D>::new(p.w, p.h, para_o_after::<D>(px)).map_err(|e| e.to_string())?)
                }
                _ => None,
            };
            self.fx.set_layer_param(*i, camada).map_err(erro)?;
        }
        Ok(())
    }

    /// A imagem, o tempo e os controles do quadro.
    fn prepara(&mut self, ficha: &Ficha, params: &PluginParams, p: &Pedido) -> Result<(), String> {
        match profundidade(&self.fx) {
            PixelDepthKind::F32 => self.entrada::<Depth32>(p)?,
            PixelDepthKind::U16 => self.entrada::<Depth16>(p)?,
            _ => self.entrada::<Depth8>(p)?,
        }
        // Centésimos de quadro: dá para cair entre dois quadros (tempo remapeado).
        let por_segundo = (p.quadros * 100.0).round().clamp(100.0, 1e6);
        let t = (p.tempo * por_segundo).round().clamp(-1e9, 1e9) as i32;
        self.fx.set_time(Time::new(t, 100, por_segundo as u32).ok_or("tempo inválido")?);
        for l in &ficha.liga {
            if l.botao {
                continue;
            }
            let Some(valor) = self.valor(ficha, params, &l.id, l.indice) else { continue };
            self.fx.set_param(l.indice, valor).map_err(erro)?;
        }
        Ok(())
    }

    fn valor(&self, _ficha: &Ficha, params: &PluginParams, id: &str, i: usize) -> Option<ParamValue> {
        let c8 = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Some(match self.fx.param_kind(i)? {
            ParamKind::FloatSlider => ParamValue::Float(params.f(id)),
            ParamKind::FixedSlider => ParamValue::Fixed(params.f(id) as f32),
            ParamKind::Slider => ParamValue::Slider(params.f(id).round() as i32),
            ParamKind::Checkbox => ParamValue::Checkbox(params.b(id)),
            ParamKind::Popup => ParamValue::Popup(params.f(id) as i32 + 1),
            ParamKind::Angle => ParamValue::Angle(params.f(id) as f32),
            ParamKind::Point => {
                let [x, y] = params.point(id);
                ParamValue::Point { x: x as f32, y: y as f32 }
            }
            ParamKind::Point3D => {
                let [x, y, z] = params.point3(id);
                ParamValue::Point3D { x, y, z }
            }
            ParamKind::Color => {
                let [r, g, b, _] = params.color(id);
                ParamValue::Color { red: c8(r), green: c8(g), blue: c8(b), alpha: 255 }
            }
            _ => return None,
        })
    }

    /// Aperta os botões que acabaram de ser ligados. Num efeito recém-aberto nada é apertado:
    /// reabrir um projeto não pode abrir janelas.
    fn aperta(&mut self, caminho: &Path, ficha: &Ficha, params: &PluginParams) {
        let novo = self.botoes.is_empty();
        let mut apertar = vec![];
        let opcoes = ficha.manifest.params.iter().any(|p| p.id == OPCOES).then(|| (OPCOES.to_string(), 0));
        for (id, i) in ficha.liga.iter().filter(|l| l.botao).map(|l| (l.id.clone(), l.indice)).chain(opcoes) {
            let ligado = params.b(&id);
            let antes = self.botoes.insert(id, ligado).unwrap_or(ligado);
            if ligado && !antes && !novo {
                apertar.push(i);
            }
        }
        for i in apertar {
            // A janela de opções (licença, sobre) abre num processo à parte: aberta aqui, ela
            // seguraria o render até o EffectCraft desistir do ajudante.
            let r = if i == 0 {
                crate::comando().and_then(|mut c| c.arg("--abrir").arg(caminho).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ()).map_err(|e| e.to_string()))
            } else {
                self.fx.user_changed_param(i).map_err(erro)
            };
            if let Err(e) = r {
                eprintln!("botão do plug-in: {e}");
            }
        }
    }

    fn saida(&self, out: &mut [[f32; 4]]) -> Result<(), String> {
        match self.fx.output_depth() {
            PixelDepthKind::F32 => do_after(self.fx.read_output::<Depth32>().map_err(erro)?.pixels(), out),
            PixelDepthKind::U16 => do_after(self.fx.read_output::<Depth16>().map_err(erro)?.pixels(), out),
            _ => do_after(self.fx.read_output::<Depth8>().map_err(erro)?.pixels(), out),
        }
        Ok(())
    }
}

impl Aex {
    pub fn new(caminho: PathBuf, ficha: Ficha) -> Aex {
        Aex { caminho, ficha }
    }

    pub fn ficha(&self) -> &Ficha {
        &self.ficha
    }

    /// Usa a cópia do plug-in deste efeito. Ela sai da lista enquanto trabalha, porque um render
    /// pode pedir outro no meio.
    fn com<R>(&self, instancia: u64, w: u32, h: u32, f: impl FnOnce(&mut Vivo) -> Result<R, String>) -> Result<R, String> {
        let chave = (self.caminho.clone(), instancia);
        let achado = VIVOS.with_borrow_mut(|v| v.remove(&chave));
        let mut vivo = match achado {
            Some(v) => v,
            None => Vivo::abre(&self.caminho, w, h)?,
        };
        let r = f(&mut vivo);
        vivo.uso = RELOGIO.with_borrow_mut(|r| {
            *r += 1;
            *r
        });
        let sobra = VIVOS.with_borrow_mut(|v| {
            v.insert(chave, vivo);
            if v.len() <= MAX_VIVOS {
                return None;
            }
            let velho = v.iter().min_by_key(|(_, x)| x.uso).map(|(k, _)| k.clone())?;
            v.remove(&velho)
        });
        drop(sobra);
        r
    }

    fn render_com(&self, frame: &mut PluginFrame, params: &PluginParams, tempo: f64, host: Option<&dyn PluginHost>) -> Result<(), String> {
        let mut camadas = vec![];
        for (l, p) in self.ficha.liga.iter().filter_map(|l| Some((l, self.ficha.manifest.params.iter().find(|p| p.id == l.id)?))) {
            if matches!(p.kind, PluginParamKind::Layer) {
                camadas.push((l.indice, host.and_then(|h| h.layer_input(&l.id, tempo)).map(|i| i.on_grid(frame.width, frame.height, frame.origin, frame.scale))));
            }
        }
        let pedido = Pedido {
            w: frame.width,
            h: frame.height,
            pixels: frame.pixels,
            escala: frame.scale,
            tempo,
            quadros: host.map_or(30.0, |h| h.frame_rate()),
            camadas,
        };
        let mut saida = vec![[0.0; 4]; pedido.pixels.len()];
        self.com(host.map_or(0, |h| h.instance_key()), frame.width, frame.height, |v| {
            v.prepara(&self.ficha, params, &pedido)?;
            v.aperta(&self.caminho, &self.ficha, params);
            v.fx.render_frame().map_err(erro)?;
            v.saida(&mut saida)
        })?;
        frame.pixels.copy_from_slice(&saida);
        Ok(())
    }
}

impl EffectPlugin for Aex {
    fn manifest(&self) -> &PluginManifest {
        &self.ficha.manifest
    }
    fn render(&self, frame: &mut PluginFrame, params: &PluginParams, time: f64) -> Result<(), String> {
        self.render_com(frame, params, time, None)
    }
    fn render_v2(&self, frame: &mut PluginFrame, params: &PluginParams, time: f64, host: &dyn PluginHost) -> Result<(), String> {
        self.render_com(frame, params, time, Some(host))
    }
    fn source(&self) -> String {
        self.caminho.to_string_lossy().into_owned()
    }
    /// Pergunta ao plug-in até onde ele desenha, como o After faz antes do render.
    fn padding(&self, params: &PluginParams, time: f64, scale: f64, layer_size: [f64; 2], instance_key: u64) -> u32 {
        if !self.ficha.cresce || layer_size.iter().any(|v| *v < 1.0) || scale <= 0.0 {
            return 0;
        }
        let [w, h] = layer_size.map(|v| (v * scale).round().clamp(1.0, 8192.0) as u32);
        let vazio = vec![[0.0; 4]; w as usize * h as usize];
        let camadas = self.ficha.liga.iter().filter(|l| self.ficha.manifest.params.iter().any(|p| p.id == l.id && matches!(p.kind, PluginParamKind::Layer)));
        let pedido = Pedido { w, h, pixels: &vazio, escala: scale, tempo: time, quadros: 30.0, camadas: camadas.map(|l| (l.indice, None)).collect() };
        let limite = MAX_BORDA.min(w.max(h) as i32);
        let borda = self.com(instance_key, w, h, |v| {
            v.prepara(&self.ficha, params, &pedido)?;
            Ok(match v.fx.frame_bounds().map_err(erro)? {
                Some([l, t, r, b]) => (-l).max(-t).max(r - w as i32).max(b - h as i32),
                // Plug-in do jeito antigo, que não informa: um quarto da camada.
                None => w.max(h) as i32 / 4,
            })
        });
        borda.unwrap_or(0).clamp(0, limite) as u32
    }
}

/// `--abrir`: a janela do plug-in (licença, opções), fora do EffectCraft.
pub fn janela(caminho: &Path) -> Result<(), String> {
    let mut v = Vivo::abre(caminho, 1000, 1000)?;
    println!("{}", v.fx.about().unwrap_or_default());
    if !v.fx.has_options_button() {
        return Err("este plug-in não tem janela de opções; os botões dele aparecem nos controles do efeito".into());
    }
    let r = v.fx.do_dialog().map_err(erro).map(|m| println!("{m}"));
    espera_as_janelas();
    r
}

/// Algumas janelas não são modais: o plug-in devolve o controle e elas continuam abertas, à
/// espera de quem entregue as mensagens do Windows. Fica aqui até a última fechar.
#[cfg(windows)]
fn espera_as_janelas() {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Console::GetConsoleWindow;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, EnumWindows, GetWindowThreadProcessId, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };
    unsafe extern "system" fn conta(janela: HWND, n: LPARAM) -> i32 {
        let mut dono = 0;
        // SAFETY: `janela` vem do EnumWindows, e `n` é o contador de quem chamou, vivo até o fim.
        unsafe {
            GetWindowThreadProcessId(janela, &mut dono);
            if dono == GetCurrentProcessId() && IsWindowVisible(janela) != 0 && janela != GetConsoleWindow() {
                *(n as *mut i32) += 1;
            }
        }
        1
    }
    let mut vazio = 0;
    while vazio < 60 {
        let mut n = 0i32;
        // SAFETY: chamadas comuns da API do Windows, na linha de execução que abriu o plug-in.
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            EnumWindows(Some(conta), &raw mut n as LPARAM);
        }
        vazio = if n == 0 { vazio + 1 } else { 0 };
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

#[cfg(not(windows))]
fn espera_as_janelas() {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ida e volta não muda a imagem, nem a transparência parcial e a luz acima de 1.
    #[test]
    fn imagem_vai_e_volta() {
        let px = [[0.2, 0.1, 0.05, 0.5], [1.0, 1.0, 1.0, 1.0], [0.0; 4], [3.0, 0.5, 0.25, 1.0]];
        let mut fim = [[9.0; 4]; 4];
        do_after(&para_o_after::<Depth32>(&px), &mut fim);
        for (a, b) in px.iter().zip(&fim) {
            assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6), "{a:?} {b:?}");
        }
        // Em 8 bits a diferença cabe num degrau, e a luz acima de 1 é cortada, como no After.
        do_after(&para_o_after::<Depth8>(&px[..3]), &mut fim[..3]);
        for (a, b) in px[..3].iter().zip(&fim) {
            assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.005), "{a:?} {b:?}");
        }
    }
}
