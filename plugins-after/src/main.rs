//! Abre plug-ins do After Effects (`.aex`) no EffectCraft.
//!
//! É um "ajudante" do EffectCraft (docs/external-helpers.md): roda separado, então um plug-in que
//! trava ou quebra não derruba o programa. Quem carrega o `.aex` é a biblioteca `aexlo` (MIT),
//! que imita o After Effects para o plug-in; aqui ficam a lista de plug-ins, a tradução dos
//! controles e a troca das imagens.
//!
//! Uso à mão, para conferir um plug-in:
//! * `effectcraft-helper-aex --descrever plugin.aex` mostra o que o EffectCraft vai receber;
//! * `effectcraft-helper-aex --testar plugin.aex saida.png` renderiza uma imagem de teste;
//! * `effectcraft-helper-aex --abrir plugin.aex` abre a janela do plug-in (licença, opções).

mod aex;
mod ficha;
mod prova;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use effectcraft_effects::plugin::EffectPlugin;
use effectcraft_helper_host::serve::{Provider, serve};

use ficha::Ficha;

/// Quantos arquivos `.aex` uma pasta pode trazer de uma vez.
const MAX_ARQUIVOS: usize = 400;

struct Ponte {
    /// Efeitos já apresentados, por arquivo.
    prontos: HashMap<PathBuf, Arc<aex::Aex>>,
}

impl Ponte {
    fn abre(&mut self, arquivos: Vec<PathBuf>) -> (Vec<Arc<dyn EffectPlugin>>, Vec<String>) {
        let (mut efeitos, mut erros): (Vec<Arc<dyn EffectPlugin>>, _) = (vec![], vec![]);
        for arquivo in arquivos {
            if let Some(e) = self.prontos.get(&arquivo) {
                efeitos.push(e.clone());
                continue;
            }
            match ficha::em_outro_processo(&arquivo) {
                Ok(f) => {
                    let e = Arc::new(aex::Aex::new(arquivo.clone(), f));
                    self.prontos.insert(arquivo, e.clone());
                    efeitos.push(e);
                }
                Err(m) => erros.push(format!("{}: {m}", arquivo.file_name().unwrap_or_default().to_string_lossy())),
            }
        }
        (efeitos, erros)
    }
}

impl Provider for Ponte {
    fn name(&self) -> String {
        "Plug-ins do After Effects".into()
    }
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }
    fn loads(&self) -> Vec<String> {
        vec!["aex".into()]
    }
    fn effects(&mut self) -> (Vec<Arc<dyn EffectPlugin>>, Vec<String>) {
        let mut arquivos = vec![];
        for pasta in pastas().into_iter().chain(lembrados()) {
            procura(&pasta, 0, &mut arquivos);
        }
        arquivos.sort();
        arquivos.dedup();
        self.abre(arquivos)
    }
    fn load(&mut self, path: &str) -> Result<(Vec<Arc<dyn EffectPlugin>>, Vec<String>), String> {
        let caminho = std::path::absolute(path).map_err(|e| e.to_string())?;
        let mut arquivos = vec![];
        procura(&caminho, 0, &mut arquivos);
        if arquivos.is_empty() {
            return Err(format!("não achei nenhum .aex em {path}"));
        }
        let r = self.abre(arquivos);
        if !r.0.is_empty() {
            lembra(&caminho);
        }
        Ok(r)
    }
    fn wants_padding(&self, efeito: &dyn EffectPlugin) -> bool {
        self.prontos.values().any(|e| e.manifest().id == efeito.manifest().id && e.ficha().cresce)
    }
    fn destroy(&mut self, instancia: u64) {
        aex::esquece(instancia);
    }
}

fn pasta_do_programa() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Onde os plug-ins são procurados sozinhos: a pasta `plugins-after` do programa e a pasta comum
/// em que os instaladores de plug-ins do After Effects gravam.
fn pastas() -> Vec<PathBuf> {
    let mut v = vec![];
    if let Some(p) = pasta_do_programa() {
        v.push(p.join("plugins-after"));
        if let Some(app) = p.parent() {
            v.push(app.join("plugins-after"));
        }
    }
    if let Some(p) = std::env::var_os("ProgramFiles") {
        v.push(PathBuf::from(p).join("Adobe").join("Common").join("Plug-ins").join("7.0").join("MediaCore"));
    }
    if let Some(p) = std::env::var_os("EFFECTCRAFT_AEX_PATH") {
        v.extend(std::env::split_paths(&p).filter(|p| !p.as_os_str().is_empty()));
    }
    v
}

fn procura(p: &Path, nivel: u32, out: &mut Vec<PathBuf>) {
    if out.len() >= MAX_ARQUIVOS {
        return;
    }
    if p.is_file() {
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("aex")) {
            out.push(p.to_path_buf());
        }
        return;
    }
    if nivel > 5 {
        return;
    }
    let Ok(lista) = std::fs::read_dir(p) else { return };
    let mut itens: Vec<PathBuf> = lista.flatten().map(|e| e.path()).collect();
    itens.sort();
    for i in itens {
        procura(&i, nivel + 1, out);
    }
}

/// O que foi aberto pelo menu fica anotado ao lado do programa, para voltar sozinho na próxima vez.
fn caderno() -> Option<PathBuf> {
    Some(pasta_do_programa()?.join("plugins-abertos.txt"))
}

fn lembrados() -> Vec<PathBuf> {
    let texto = caderno().and_then(|c| std::fs::read_to_string(c).ok()).unwrap_or_default();
    texto.lines().map(str::trim).filter(|l| !l.is_empty()).map(PathBuf::from).collect()
}

fn lembra(p: &Path) {
    let mut v = lembrados();
    if v.iter().any(|x| x == p) {
        return;
    }
    v.push(p.to_path_buf());
    if let Some(c) = caderno() {
        let texto: Vec<String> = v.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        let _ = std::fs::write(c, texto.join("\r\n"));
    }
}

/// Este mesmo programa, em outro processo e sem abrir uma janela preta de console.
fn comando() -> Result<std::process::Command, String> {
    let mut c = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    // No Linux o `mut` sobra.
    let _ = &mut c;
    Ok(c)
}

fn main() {
    // A placa de vídeo só entra se pedirem: a CUDA que os plug-ins usam não aceita placas antigas,
    // e o caminho pelo processador existe em todos.
    if std::env::var_os("EFFECTCRAFT_AEX_GPU").is_none() {
        // SAFETY: primeira linha do programa, ainda com uma linha de execução só.
        unsafe { std::env::set_var("AEXLO_DISABLE_GPU", "1") };
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args.as_slice() {
        ["--descrever", p] => ficha::imprime(Path::new(p)),
        ["--testar", p, saida, controles @ ..] => prova::testa(Path::new(p), Path::new(saida), controles),
        ["--abrir", p] => aex::janela(Path::new(p)),
        ["--ficha", p] => ficha::de(Path::new(p)).and_then(|f: Ficha| serde_json::to_string_pretty(&f).map_err(|e| e.to_string())).map(|t| println!("{t}")),
        _ => serve(&mut Ponte { prontos: HashMap::new() }),
    };
    // Fecha os plug-ins enquanto tudo deles ainda existe.
    aex::fecha_tudo();
    if let Err(m) = r {
        eprintln!("effectcraft-helper-aex: {m}");
        std::process::exit(1);
    }
}
