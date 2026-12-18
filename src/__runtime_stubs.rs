//! 🎭 剧组后台。这里的类型都是叙事道具，名字像 API，职责是把文章里的动作演出来。
//! 没有 Minecraft、JVM、JNI、图形驱动或者真实的性能测试藏在这里。

use std::collections::{BTreeMap, HashMap};

pub fn chapter(emoji: &str, title: &str) {
    println!("\n{emoji} {title}\n");
}

pub fn say(emoji: &str, line: impl std::fmt::Display) {
    println!("{emoji} {line}");
}

pub struct Llm {
    pub name: &'static str,
    pub release_page: &'static str,
}

impl Llm {
    pub fn release(name: &'static str, release_page: &'static str) -> Self {
        Self { name, release_page }
    }
}

pub struct World {
    pub year: u16,
    pub mc_community: Community,
    pub bilibili: Bilibili,
    pub programming_history: Vec<Show>,
    pub fools: Vec<Fool>,
}

impl World {
    pub fn year(year: u16) -> Self {
        chapter("🦀", "别他妈使用 Rust 重写 Minecraft 的东西了");
        say(
            "📅",
            format!("公园 {year} 年。高端溜溜梅释放，大炼钢开始。"),
        );
        Self {
            year,
            mc_community: Community::default(),
            bilibili: Bilibili,
            programming_history: Vec::new(),
            fools: vec![Fool("编程语言天梯图持有人")],
        }
    }
}

#[derive(Default)]
pub struct Community {
    pub furnaces: usize,
}

impl Community {
    pub fn smelt_steel_in_native(&mut self, _llms: &[Llm]) {
        self.furnaces += 1;
    }

    pub fn report(&self) {
        say(
            "🔥",
            format!("社区已点燃 {} 座 Native 高炉。", self.furnaces),
        );
    }
}

pub struct Bilibili;

impl Bilibili {
    pub fn upload_video(&self, project: &Mod, title: &str) {
        say("📺", format!("【{}】{title}", project.name));
    }
}

pub struct Mod {
    pub name: &'static str,
    pub language: &'static str,
    pub repository: &'static str,
}

impl Mod {
    pub fn rewrite_chunk_gen_in_native(repository: &'static str) -> Self {
        Self {
            name: "CoreSwap",
            language: "C++ / Rust / 总之 Native",
            repository,
        }
    }
}

pub struct Horizon {
    pub version: &'static str,
    pub language: &'static str,
    pub pgo: bool,
    pub mod_ecosystem: bool,
}

impl Horizon {
    pub fn rewrite_mc_in_rust(version: &'static str) -> Self {
        Self {
            version,
            language: "Rust",
            pgo: false,
            mod_ecosystem: false,
        }
    }
}

pub enum Show {
    Clown(&'static str),
}

pub struct Fool(pub &'static str);

impl Fool {
    pub fn yell(&self, sentence: &str) {
        say("🤓", format!("{}：{sentence}", self.0));
    }

    pub fn climax(&self) {
        say("📈", "天梯图：出示。因果关系：跳过。高潮：开始。");
    }
}

pub struct Program {
    pub language: &'static str,
    pub form: &'static str,
    pub optimization_information: Vec<&'static str>,
}

impl Program {
    pub fn java_bytecode() -> Self {
        Self {
            language: "Java",
            form: "字节码",
            optimization_information: Vec::new(),
        }
    }

    pub fn jit_compile(mut self, runtime_profile: &[&'static str]) -> Self {
        self.form = "机器码";
        self.optimization_information = runtime_profile.to_vec();
        say(
            "☕",
            "JIT 发力：Java 字节码 → 机器码。语言鄙视链并未参与 CPU 执行。",
        );
        self
    }
}

pub struct JavaRuntime {
    pub native_libraries: Vec<&'static str>,
}

impl JavaRuntime {
    pub fn pure() -> Self {
        Self {
            native_libraries: Vec::new(),
        }
    }

    pub fn create_native_window(&self) -> Result<&'static str, &'static str> {
        if self.native_libraries.contains(&"LWJGL") {
            Ok("🪟 原生窗口：由 Native 库提供能力")
        } else {
            Err("纯 JVM 道具没有窗口系统接口：需要 Native 提供这个能力")
        }
    }

    pub fn load_native(&mut self, library: &'static str) {
        self.native_libraries.push(library);
        say("🔌", format!("加载 {library}：补能力。"));
    }
}

#[derive(Default)]
pub struct VirtualDisk {
    files: BTreeMap<&'static str, String>,
}

impl VirtualDisk {
    pub fn write_json(&mut self, path: &'static str, content: impl Into<String>) {
        self.files.insert(path, content.into());
        say("💾", format!("[道具硬盘] Java → {path} → Native"));
    }

    pub fn read_json(&self, path: &str) -> &str {
        self.files.get(path).expect("剧组把 JSON 道具放丢了")
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

pub struct NativeBridge {
    pub process_id: u32,
    pub seed: i64,
    pub world_height: i32,
    pub settings_file: &'static str,
    pub biome_params_file: &'static str,
    pub blocks: HashMap<&'static str, i32>,
}

impl NativeBridge {
    pub fn initDim(
        seed: i64,
        settings_file: &'static str,
        biome_params_file: &'static str,
        world_height: i32,
        disk: &VirtualDisk,
    ) -> Self {
        let _settings_json = disk.read_json(settings_file);
        let _biome_json = disk.read_json(biome_params_file);
        say(
            "🛂",
            "同一个进程，先收两份 JSON。世界高度本人则已通过参数抵达现场。",
        );
        Self {
            process_id: std::process::id(),
            seed,
            world_height,
            settings_file,
            biome_params_file,
            blocks: HashMap::new(),
        }
    }

    pub fn registerBlock(&mut self, name: &'static str, java_raw_id: i32) -> i32 {
        let rust_dynamic_id = 10_001 + self.blocks.len() as i32;
        self.blocks.insert(name, rust_dynamic_id);
        say(
            "🧱",
            format!("{name}：Java raw id = {java_raw_id}，Rust 动态 id = {rust_dynamic_id}"),
        );
        rust_dynamic_id
    }

    pub fn world_height_via_jni(&self) -> i32 {
        self.world_height
    }
}

pub struct PaperLetter {
    pub language: &'static str,
    pub amount: u8,
    pub purpose: &'static str,
    pub intermediaries: Vec<&'static str>,
}

impl PaperLetter {
    pub fn ask_for_takeout_in_lojban(amount: u8) -> Self {
        Self {
            language: "逻辑语",
            amount,
            purpose: "吃顿外卖",
            intermediaries: vec!["翻译", "打印机", "信封", "邮局", "传话太监"],
        }
    }
}

pub struct JavaIntMatrix {
    pub chunks: usize,
    pub height: usize,
}

impl JavaIntMatrix {
    pub fn payload_bytes(&self) -> usize {
        self.chunks * 16 * 16 * self.height * size_of::<i32>()
    }
}

#[derive(Default)]
pub struct Customs {
    pub crossings: usize,
    pub declared_bytes: usize,
}

impl Customs {
    pub fn declare(&mut self, matrix: &JavaIntMatrix, direction: &str) {
        let bytes = matrix.payload_bytes();
        self.crossings += 1;
        self.declared_bytes += bytes;
        say(
            "🛃",
            format!(
                "{direction}：int[][]，{} 区块，{bytes} B（{:.2} MB）请出示护照。",
                matrix.chunks,
                bytes as f64 / 1_000_000.0
            ),
        );
    }
}

pub struct SmokeTest {
    pub did_not_crash: bool,
    pub proves_correct_terrain: bool,
    pub proves_faster_game: bool,
}

impl SmokeTest {
    pub fn process_survived() -> Self {
        Self {
            did_not_crash: true,
            proves_correct_terrain: false,
            proves_faster_game: false,
        }
    }
}

pub struct FpsSeries {
    pub name: &'static str,
    pub samples: [u16; 57],
}

impl FpsSeries {
    pub fn mean(&self) -> f64 {
        self.samples.iter().map(|&fps| u32::from(fps)).sum::<u32>() as f64
            / self.samples.len() as f64
    }

    pub fn print(&self) {
        let min = self.samples.iter().min().unwrap();
        let max = self.samples.iter().max().unwrap();
        let levels = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        // 三条线统一按原图 0..1200 FPS 缩放，不能各自归一化制造视觉上的势均力敌。
        let sparkline: String = self
            .samples
            .iter()
            .map(|&fps| levels[(usize::from(fps) * 7 / 1200).min(7)])
            .collect();
        println!(
            "  {}\n    均值 {:.2} FPS · 范围 {min}–{max} · 57 个原文样本\n    {sparkline}",
            self.name,
            self.mean()
        );
    }
}
