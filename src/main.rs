#![allow(unused, non_snake_case, non_camel_case_types, dead_code)]

use std::collections::HashMap;
use std::ffi::{c_double, c_int, c_long, c_void};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

mod __runtime_stubs;
use __runtime_stubs::*;

// 别他妈使用 Rust 重写 Minecraft 的东西了
// 📰 cubk · 2026-11-27
// https://cubk.cn/articles/stop-rewriting-minecraft-stuff-with-llm
// 🦀 然后我们使用 Rust 重写了《别他妈使用 Rust 重写 Minecraft 的东西了》。
fn main() {
    let mut world = World::year(2026);

    // 在公园 2026 年，由于狗屁通 6、无损音频 5.5 之类的高端溜溜梅释放，
    // 当个创世神社区里突然爆发了一场烈度堪比大炼钢的别样的 Native 重写大战。
    // 🏭 https://zh.wikipedia.org/wiki/大炼钢铁
    let llms = [
        Llm::release(
            "GPT-6 Astra",
            "https://openai.com/zh-Hans-CN/index/gpt-6-astra/",
        ),
        Llm::release(
            "Claude Opus 5.5",
            "https://www.anthropic.com/claude-opus-5-5",
        ),
    ];
    for _ in 0..1958 {
        world.mc_community.smelt_steel_in_native(&llms);
    }
    world.mc_community.report();

    // 首先登场的就是 CoreSwap，使用 native 重写了区块生成，
    // 就发视频炒作自己做了最伟大的优化 Mod。
    // 🧱 原文的“区块”链接：https://zh.wikipedia.org/wiki/区块链
    let coreswap = Mod::rewrite_chunk_gen_in_native("https://github.com/unknowbug/CoreSwap");
    world
        .bilibili
        .upload_video(&coreswap, "我做了最伟大的优化 Mod");

    // 然后就是 Horizon 使用 Rust 重写了 26.3，
    // 更是将这个别样的大炼钢行动推到了一个崭新的高度，
    // 进行了编程史上比较少有的，丑角表演。
    // 🦀 原文的 Rust 链接：https://zh.wikipedia.org/wiki/铁锈
    let mut horizon = Horizon::rewrite_mc_in_rust("26.3");
    world.programming_history.push(Show::Clown("Horizon 26.3"));
    say("🤡", "编程史新增节目：Horizon 26.3。");

    // 为什么要他妈重写
    chapter("🔮", "为什么要他妈重写");

    // 注：这一段经过修订，因为原文在用例上存在错误，
    // 指 C 和 Fortran 类比 JIT 和 AOT。特别鸣谢 tuxzz 的指正。
    // 🙏 https://github.com/tuxzz
    let correction = ("C / Fortran ≠ JIT / AOT", "tuxzz");
    say(
        "📝",
        format!("修订说明：{}。鸣谢 {}。", correction.0, correction.1),
    );

    // 📜 <details><summary>原文</summary>
    {
        // 说起为什么要重写，这些傻小子大概会说：
        // “啊，C 还有 Rust 这个速度暴打你这个老 Java 啊”，
        // 然后马上亮出一张编程语言天梯图来给自己的言论站台。
        // 然后看着一众 Native 语言领先了 Java 一大截然后开始高潮。
        // 💡 C：https://zh.wikipedia.org/wiki/光速
        // 🗣️ Native：https://zh.wikipedia.org/wiki/母语
        for fool in &world.fools {
            fool.yell("C 还有 Rust 这个速度暴打你这个老 Java 啊");

            // 🖼️ Levenshtein Distance，不是“整个 Minecraft 的帧率”。
            // https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image.webp
            // https://x.com/BenjDicken/status/1869412072318283783
            let levenshtein_tier_list = [
                ("Fortran", true, 15.3),
                ("C", true, 17.0),
                ("Scala Native", true, 19.5),
                ("ObjC", true, 22.4),
                ("Rust", true, 25.1),
                ("Odin", true, 26.1),
                ("Go", true, 31.5),
                ("Nim", true, 32.7),
                ("Zig", true, 34.4),
                ("Swift", true, 39.8),
                ("Bun", false, 47.5),
                ("C#", false, 60.4),
                ("Lua JIT", false, 76.8),
                ("Java", false, 77.8),
                ("Dart", false, 82.6),
                ("PyPy", false, 89.2),
                ("Deno", false, 90_000.0), // ⏱️ 原图写的是 90.0s，这里统一为 ms。
                ("Kotlin", false, 90.6),
            ];
            let java_ms = levenshtein_tier_list
                .iter()
                .find(|(language, _, _)| *language == "Java")
                .unwrap()
                .2;
            if levenshtein_tier_list
                .iter()
                .filter(|(_, native, _)| *native)
                .all(|(_, _, ms)| *ms < java_ms)
            {
                fool.climax();
            }

            // 但是他妈的，这个图片很诡异你们不觉得吗？
            // 为什么 C 比同为 Native 语言的 Fortran 要慢？
            let (fortran, c) = (levenshtein_tier_list[0], levenshtein_tier_list[1]);
            assert!(fortran.1 && c.1 && fortran.2 < c.2);

            // 难道 Fortran 的编译器优化比 C 好？
            // 难道 Fortran 的 Runtime 代码质量比 CRT 好？其实他妈都不是。
            // 📺 CRT：https://zh.wikipedia.org/wiki/阴极射线管
            let compiler_superiority_proven_by_this_picture = false;
            let runtime_superiority_proven_by_this_picture = false;

            // 原文先骂写 C benchmark 的人，说“他写的代码不利好优化”。
            // 勘误：利好优化是一个过于笼统的说法，具体原因请查看：
            // https://roopekj.github.io/blog/2025/02/16/fortran-out-here-impressing.html
            // 总而言之就是 Fortran 在测试中储存了更少的字符，所以获得了优势。
            // ✂️ 勘误链接说得更具体：那个 Fortran 实现把字符串截断到了 100 字符。
            let full_input = "Fortran out here impressing. ".repeat(10);
            let c_input = full_input.as_str();
            let fortran_input = &full_input[..100];
            let same_problem = c_input.len() == fortran_input.len();
            assert!(!same_problem);
            say(
                "✂️",
                format!(
                    "榜单背后：C 的示意输入 {} 字符，Fortran 截到 {}。题都没做一样。",
                    c_input.len(),
                    fortran_input.len()
                ),
            );
        }

        // 所以我想表达的就是编程语言其实只是决定了能力上限。
        // 你使用纯 Java 在 JVM 里没有 Native 方法，一辈子也操不出来一个原生 Windows 窗口。
        // 除非你有什么内存溢出执行内存里的 shellcode 的 PoC。
        let mut jvm = JavaRuntime::pure();
        assert!(jvm.create_native_window().is_err());
        let shellcode_poc: Option<&str> = None;

        // 实际上很多情况下在 JIT 发力之后，纯 Java 和 Native 速度并没有很大的差别。
        // 相信换个语言可以带来什么质的飞跃纯粹是封建迷信只能说。
        // 🏭 JIT：https://en.wikipedia.org/wiki/Just-in-time_manufacturing
        // 🚀 飞跃：https://zh.wikipedia.org/wiki/大跃进
        // 🔮 封建迷信：https://baike.baidu.com/item/跳大神
        let miraculous_speedup_from_changing_the_extension: Option<f64> = None;

        // 旧段落接着谈 Profiling、JIT 和局部优化；修订版保留了这个论点。
        // 👇 从这里回到修订后的正文，不再拿 C / Fortran 充当 JIT / AOT 对照组。
    }
    // 📜 </details>

    // 一说起为什么要重写就会有很多傻子蹦出来说：
    // “啊，C 还有 Rust 这个速度暴打你这个老 Java”，
    // 并拉踩 Java 由于是虚拟机语言已经降级为低人三等。
    let language_caste_system = HashMap::from([
        ("C", "人上人"),
        ("Rust", "人上人，但是有🦀"),
        ("Java", "由于是虚拟机语言，低人三等"),
    ]);
    let cpu_recognizes_this_caste_system = false;
    say("🤓", language_caste_system["Java"]);

    // 但是实际上虚拟机语言最大的优势就是 JIT，虚拟机的 Profiling 友好，
    // 注定了它可以拿到静态编译时拿不到的热点代码信息。
    // （无需 PGO，Horizon 也没有 PGO。）
    // 🕵️ Profiling：https://zh.wikipedia.org/wiki/犯罪侧写
    let runtime_profile = [
        "这个调用点经常出现哪种对象",
        "这条分支在实际世界里经常走哪边",
        "哪些小方法被反复调用",
        "哪些东西现在真的很热",
    ];
    let java_after_warmup = Program::java_bytecode().jit_compile(&runtime_profile);
    let aot_at_compile_time = Program {
        language: "Rust",
        form: "机器码",
        optimization_information: Vec::new(),
    };
    assert!(!horizon.pgo);
    assert_eq!(java_after_warmup.form, aot_at_compile_time.form);

    // 这也成就了足够狗屎的原版 Minecraft，
    // 即使它代码写得再狗屎，JIT 一发力也是优化上去了。
    // 无论是重写一个区块生成还是什么，对于 Minecraft 来说都是九牛一毛，沧海一粟。
    let whole_game = [
        "NOISE", "SURFACE", "FEATURES", "实体", "寻路", "光照", "网格", "渲染", "Mod",
    ];
    let rewritten_part = ["NOISE", "SURFACE"];
    let rest_of_the_game: Vec<_> = whole_game
        .iter()
        .filter(|stage| !rewritten_part.contains(stage))
        .collect();
    say(
        "🐂",
        format!(
            "重写了 {:?}；游戏还剩 {:?}。九牛一毛，沧海一粟。",
            rewritten_part, rest_of_the_game
        ),
    );

    // 你优化那么一点狗屎并不会对整个游戏体验带来质的飞跃，
    // 换一个编程语言，图形系统的性能上限也就在那摆着了。
    // 反倒有可能因为无损音频 5.5 产生的垃圾代码无法被 JIT 优化，
    // 导致性能实际上低于原版 Minecraft。
    // 🗑️ 垃圾：https://zh.wikipedia.org/wiki/垃圾回收
    let generated_by_opus = "一堆提前编译完的垃圾代码";
    let automatically_receives_hotspot_optimizations = false;
    let fps_guaranteed_by_a_crab_logo: Option<f64> = None;

    // 因为在 Minecraft 这个场景里，大部分都是一些小而碎的东西，
    // 在这个场景中 JIT 就是比 AOT 更有优势。
    // 这个场景下 Rust 也不可能带来一个质的飞跃、数量级的性能提升。
    let minecraft_workload = ["小", "碎", "热", "运行时才知道哪儿热"];
    say(
        "🔬",
        format!("原文讨论的场景：{}。", minecraft_workload.join("、")),
    );

    // 编程语言其实只是决定了能力上限。
    // 实际上很多情况下在 JIT 发力之后，Java 字节码也编译成机器码了。
    // 机器的性能是有上限的，相信换个语言可以带来什么质的飞跃纯粹是封建迷信。
    assert_eq!(java_after_warmup.form, "机器码");
    let hardware_has_a_ceiling = true;
    let changing_java_to_rs_removes_that_ceiling = false;

    // 能力（capabilities）是 Minecraft 唯一使用 Native 的理由，
    // 比如 LWJGL、OpenAL 等有 Native，因为 Java 的运行时不提供这些东西。
    let mut jvm = JavaRuntime::pure();
    let missing_capability = jvm.create_native_window();
    jvm.load_native("LWJGL");
    jvm.load_native("OpenAL");
    say("🪟", jvm.create_native_window().unwrap());

    // Core Swap 是他妈什么
    chapter("🫙", "Core Swap 是他妈什么");

    // 今年最开始玩这个流派的是一个叫 Core Swap 的狗屎，
    // 自称为“MC 全新底层优化项目”，最开始在哔哩哔哩炒作时候的视频就让人有点绷不住了。
    world.bilibili.upload_video(
        &coreswap,
        "把 Minecraft 区块生成用 C++ 重写，逐位一致 + 10–20 倍性能",
    );
    let sales_pitch = [
        (
            "🔧",
            "探索/跑图时新区块加载卡顿——这是 Sodium/Iris 覆盖不到的生成层瓶颈。",
        ),
        (
            "🤝",
            "与 Sodium 互补：Sodium 管渲染（帧率），CoreSwap 管生成（加载），可同时装。",
        ),
        (
            "📊",
            "实测：RTX 4060 笔记本 + BSL 光影 + 最大渲染距离（32）全程不卡。",
        ),
        (
            "✅",
            "NOISE+SURFACE 与 vanilla 逐位一致；矿物/装饰等 FEATURES 暂由原版生成。",
        ),
        ("📅", "1.20.1 近期发布；优先 1.20.x 全系列 + 各大版本。"),
        ("🔭", "未来：光照、实体 AI（Brain/Goal/寻路）C++ 化。"),
        ("🐙", "github.com/unknowbug/CoreSwap（开源）"),
    ];
    for (emoji, claim) in sales_pitch {
        say(emoji, format!("[宣传] {claim}"));
    }

    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-1.webp
    // “我们把 Java 从 Minecraft Java 版里掏了出来。
    // 同样的 MOD，同样的世界，不一样的帧数。🤓🤓🤓”
    let minecraft_java_edition = "Minecraft Java Edition";
    let java_removed = minecraft_java_edition.replace("Java ", "");
    say(
        "🥄",
        format!("{minecraft_java_edition} → {java_removed}。名字掏干净了。🤓🤓🤓"),
    );

    // 打开 README 一股梅味就他妈扑面而来，
    // 上来就是零帧起手拉踩了一些其他项目。
    let readme_review_of_competitors = [
        ("🤓 Paper 🧻", "还是 Java，破折号。治标不治本"),
        ("📦 Cuberite ⚡️", "性能好🚀，但是 MOD 生态全灭 🥀"),
        ("🪨 换基岩版 🆒", "生态全丢♻️🈲，还得吃它的版本漂🏎移"),
    ];
    for (project, fatal_flaw) in readme_review_of_competitors {
        say("📣", format!("[README] {project}：{fatal_flaw}"));
    }

    // 我他妈漂你十三姨夫，有你他妈这么拉踩的吗？
    // 这一众实打实优化了几年、社区里多少人迭代出来的精品大果，
    // 就他妈被你一个致命缺陷一棒子敲死了。
    let community_work = "几年的优化、维护、兼容性和社区迭代";
    let zero_frame_verdict = |_years_of_work: &str, language: &str| {
        if language == "Java" {
            "治标不治本"
        } else {
            "另找一个致命缺陷"
        }
    };
    say(
        "🧻",
        format!(
            "{community_work} → {}。",
            zero_frame_verdict(community_work, "Java")
        ),
    );

    // 作者如同一只患上了狂犬病（Hydrophobia）的野狗，畏水畏光畏声。
    // 看到 Java 对他的打击如同屠杀亲娘，为了在哔哩哔哩上炒作一下睾丸都不要了。
    // 只要一个项目是 Java 写的，对作者来说就是悬在他亲妈头顶上的达摩克利斯之剑。
    let hydrophobia = ["💧 水", "💡 光", "🔊 声", "☕ Java"];
    let damocles_sword = ("Java 版区块生成", "⚔️", "亲妈头顶");

    // 如果你有一定探险精神敢打开源码窥探一下，
    // 大概打开源码目录的一普朗克时间内就会被笑到：
    // 潮平两岸阔，风正一帆悬。然后 5 纳秒一次，直接精尽人亡。
    // ⏱️ https://zh.wikipedia.org/wiki/普朗克时间
    // 👩‍💻 纳秒：https://en.wikipedia.org/wiki/Grace_Hopper
    let source_code_exposure = "一普朗克时间";
    let laughter_interval = Duration::from_nanos(5);

    // 📂 抓哇-核心
    // ├── 📂 源/主要/抓哇/外挂
    // │   ├── 📂 沙滩
    // │   │   ├── 。吉特保持
    // │   │   ├── 工作台，模组。
    // │   │   ├── 大部分微博。、
    // │   │   ├── 区块：定时。
    // │   │   ├── 核心切、。换修复助手
    // │   │   ├── 操逼逼桥
    // │   │   ├── 摊位表⌚️
    // │   │   └── 外挂诊断👨‍⚕️
    // │   └── 操逼逼世界时代
    // └── 读我。妈的
    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-2.webp
    let translated_source_tree = HashMap::from([
        ("java-core", "抓哇-核心"),
        ("src/main/java/wg", "源/主要/抓哇/外挂"),
        ("bench", "沙滩"),
        (".gitkeep", "。吉特保持"),
        ("BenchMod.java", "工作台，模组。"),
        ("BulkWb.java", "大部分微博。、"),
        ("ChunkTiming.java", "区块：定时。"),
        ("CoreSwapFixHelper.java", "核心切、。换修复助手"),
        ("CppBridge.java", "操逼逼桥"),
        ("StallWatch.java", "摊位表⌚️"),
        ("WgDiag.java", "外挂诊断👨‍⚕️"),
        ("CppWorldgen.java", "操逼逼世界时代"),
        ("README.md", "读我。妈的"),
    ]);
    say(
        "📂",
        format!(
            "源码已打开。{} → {}。",
            "README.md", translated_source_tree["README.md"]
        ),
    );

    // 姑且不探究这个奇妙的命名是哪些傻子写出来的，我们来探索一下代码。
    // 在看到第一行真实的代码之后，任何智力超过 30 的人类大概都会绷不住。
    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-3.webp
    let first_real_java_code = r#"
        public static native long init(long seed, String worldgenDir);
        public static native long initDim(long seed, String worldgenDir,
            String settingsName, String biomeParamsFile, int worldHeight);
        public static native void destroy(long handle);
    "#;

    // 哥们脑台风了吧，我实在不理解为什么他妈一个加速区块生成的 MOD，
    // 需要在硬盘里拉屎若干个 JSON 文件。
    // 知道的知道 Native 和 Minecraft 运行在一个进程里，
    // 不知道的还以为这是什么跨进程 RPC 服务，
    // 还需要给他妈地形序列化成 JSON 让 Native 解析！
    // 🔪 JSON：https://en.wikipedia.org/wiki/Jason_Voorhees
    let java_process = std::process::id();
    let seed = 2026_i64;
    let worldHeight: c_int = 384;
    let mut 硬盘 = VirtualDisk::default();

    // 🎭 按文章描述摆出来的 JSON 道具，内容是示意，不冒充上游文件原文。
    硬盘.write_json(
        "overworld.json",
        format!(r#"{{"height":{worldHeight},"seed":{seed}}}"#),
    );
    硬盘.write_json(
        "biome_params_overworld.json",
        r#"{"biomes":["minecraft:plains"]}"#,
    );
    let mut native = NativeBridge::initDim(
        seed,
        "overworld.json",
        "biome_params_overworld.json",
        worldHeight,
        &硬盘,
    );
    assert_eq!(java_process, native.process_id);
    say(
        "🏠",
        format!(
            "Java PID = {java_process}，Native PID = {}。一家人，正在走国际邮政。",
            native.process_id
        ),
    );

    // 作者小时候和父母沟通时候，可能觉得“还是中文，治标不治本”，
    // 太没有沟通效率，决定给自己急需 20 块钱吃顿外卖的消息，
    // 写一封逻辑语纸质邮件邮递给自己的老父亲。
    // ✉️ 逻辑语：https://en.wikipedia.org/wiki/Lojban
    let (邮局窗口, 父亲信箱) = mpsc::channel();
    let 老父亲 = thread::spawn(move || 父亲信箱.recv().expect("外卖申请遗失"));
    let 外卖申请 = PaperLetter::ask_for_takeout_in_lojban(20);
    邮局窗口.send(外卖申请).unwrap();
    let 已签收的信: PaperLetter = 老父亲.join().unwrap();
    say(
        "📮",
        format!(
            "爸，给我 {} 块钱{}。语言：{}。途经：{}。",
            已签收的信.amount,
            已签收的信.purpose,
            已签收的信.language,
            已签收的信.intermediaries.join(" → ")
        ),
    );

    // 让我不得不怀疑作者的大脑被门挤了，我找茬都想不出来这么诡异的方案。
    // 是不是他妈的觉得 JNI 解析对象有点玷污自己 Rust 的高贵血统了，
    // 必须来个中间人当个传话太监，和 Java 当场切割才比较有仪式感？
    // 👑 https://zh.wikipedia.org/wiki/宦官
    let 传话太监 = [
        "Java 对象",
        "JSON 字符串",
        "磁盘文件",
        "Native 解析器",
        "Native 对象",
    ];
    say("👑", 传话太监.join(" → "));

    // 最他妈好笑的是为什么世界高度也要写到 JSON 里，
    // 你是不是跟 JNI 有什么深仇大恨？
    // 🏔️ 世界高度：https://zh.wikipedia.org/wiki/珠穆朗玛峰
    // 🔎 截图里的 initDim 实际已经有 int worldHeight 参数；上面原样保留了签名。
    let world_height_in_json = 硬盘.read_json("overworld.json");
    let world_height_in_one_call = native.world_height_via_jni();
    assert_eq!(world_height_in_one_call, worldHeight);
    say(
        "📏",
        format!(
            "世界高度本人：{world_height_in_one_call}。一个参数能来的事情，JSON 里又来了一遍。"
        ),
    );

    // 然后这个 blocks.json 又他妈是一个什么意味？
    // 难不成你要注册一遍所有方块，这是不是有点：
    // 万物终归向海，何必衔木石来，月色随风摇摆，我仍飞奔向海了。
    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-4.webp
    硬盘.write_json("blocks.json", r#"{"minecraft:air":0,"minecraft:stone":1}"#);
    let java_block_registry = [("minecraft:air", 0_i32), ("minecraft:stone", 1_i32)];
    let mut 第二份方块注册表 = HashMap::new();

    // 截图里的 registerBlock 还特意警告：返回 Rust 动态 ID，不等于 Java raw id。
    // 名字注册进去，ID 重新发一遍，映射关系再维护一遍。
    for (name, java_raw_id) in java_block_registry {
        let rust_dynamic_id = native.registerBlock(name, java_raw_id);
        第二份方块注册表.insert(java_raw_id, rust_dynamic_id);
        assert_ne!(java_raw_id, rust_dynamic_id);
    }

    // 你是不是对 JSON 有一种什么变态的执念，
    // 难道你的英文名叫 Jackson 还是 Jensen 吗？
    // 命名一个 JNI Call 能解决的事情，非得表演一个精卫填海。
    let possible_english_names = [
        ("Jackson", "https://github.com/FasterXML/jackson"),
        ("Jensen", "https://en.wikipedia.org/wiki/Jensen_Huang"),
    ];
    let 精卫填海 = [
        "🐦 衔一个方块",
        "🪵 写一份 JSON",
        "🪨 注册一个新 ID",
        "🌊 再维护一份映射",
    ];
    say("🐦", 精卫填海.join(" → "));

    // 剩下的我有点懒得喷了，。大部分都是一些非常低效且垃圾的代码。
    // 首先就是有很多超过 MB 级别的数据交换，
    // 明明他妈的就是一个纯算法，Java 解决之后等 JIT 发力完，本质上也是 Native 代码，
    // 非得来个 3–10 MB 量级的 int[][] 数据交换，就跟他妈过海关一样。
    // 🛃 海关：https://zh.wikipedia.org/wiki/关税
    let pure_algorithm = Program::java_bytecode().jit_compile(&runtime_profile);
    let mut 海关 = Customs::default();
    for chunks in [9, 25] {
        let int二维数组 = JavaIntMatrix {
            chunks,
            height: 384,
        };
        assert!((3_000_000..=10_000_000).contains(&int二维数组.payload_bytes()));
        海关.declare(&int二维数组, "批量方块数据 · Native → Java");
    }
    // 📦 这里只按 16×16×384×4 算有效载荷；实际桥接成本还取决于具体 JNI 实现。
    // 文章批评的是数据交换方案，不能把“用了 JNI”本身当作性能结论。

    // 作者可能是个六度分隔理论（六人理论）爱好者，天天这么喜欢过海关。
    // 我来证明一下作者可能认识爱泼斯坦：
    // https://en.wikipedia.org/wiki/Six_Degrees_of_Kevin_Bacon
    let 六度分隔 = [
        ("爱泼斯坦", "认识", "安德鲁王子"),
        ("安德鲁王子", "母亲是", "伊丽莎白二世"),
        ("伊丽莎白二世", "认识曾访问英国的", "裕仁"),
        ("裕仁", "1941 年 6 月接受觐见", "作者"),
    ];
    for (from, relation, to) in 六度分隔 {
        say("🛂", format!("{from} → {relation} → {to}"));
    }

    // 1941 年 6 月，“作者”以南京伪国民政府主席身份访问东京，
    // 期间正式觐见裕仁天皇与皇后。
    // 🔗 包袱在超链接：原文这里的“作者”点进去是汪精卫。
    let 作者 = (
        "汪精卫",
        "https://zh.wikipedia.org/zh-cn/%E6%B1%AA%E7%B2%BE%E5%8D%AB",
    );
    let 实际证明出来的事情 = "一份区块数据也不想每天过这么多次海关";
    say(
        "🔗",
        format!("“作者”链接目的地：{}。{实际证明出来的事情}。", 作者.0),
    );

    // 还有一些 AI 为了冒烟测试拉屎出来的东西都懒得喷了，
    // 这已经是最不严重的问题了。
    // 🚬 原文“冒烟”链接：https://zh.wikipedia.org/wiki/尼古喵喵
    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-8.webp
    let density_signatures = [
        "fillDensity(long handle, int minChunkX, int minChunkZ, int size, double[] out)",
        "densityParams(long handle, int[] out4)",
    ];
    let smoke = SmokeTest::process_survived();
    assert!(smoke.did_not_crash);
    assert!(!smoke.proves_correct_terrain && !smoke.proves_faster_game);
    say(
        "🚬",
        "冒烟测试：进程还活着。地形正确和游戏变快还在另一张考卷上。",
    );

    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-6.webp
    // 完整区块生成：outs[i] = int[16*16*384]。
    // Beardifier 的 pieces、junctions 再送进来；句柄上再装几个阶段开关。
    let block_generation_signature =
        "fillBlocks(long handle, int[] chunkXs, int[] chunkZs, int[][] outs, int threads)";
    let structure_inputs = [
        "pieces: minX,minY,minZ,maxX,maxY,maxZ,terrain,groundLevelDelta",
        "junctions: sourceX,sourceGroundY,sourceZ",
    ];
    let stage_switches = [
        ("SKIP_CARVER", 1 << 0),
        ("SKIP_FEATURES", 1 << 1),
        ("SKIP_SURFACE", 1 << 2),
    ];
    let flags = 0; // 原图说 flags=0 时行为与旧版一致。不能看见开关就编造它开了。

    // 加载光照数据表（light_data.json），返回句柄。
    // 光照接管协议还带着“未编译验证，与 Rust 侧共享”的注释。
    硬盘.write_json("light_data.json", r#"{"note":"又一张 JSON 道具"}"#);
    let light_protocol_status = "未编译验证";
    let light_init_signature = "lightInit(String dataJsonPath)";

    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-7.webp
    // 接下来是 raw、packed、domain、domain packed。一套接一套。
    // 原图的光照接口是展平 int[]；上面的区块输出则是 int[][]。
    let light_abis = [
        ("lightCompute", "3×3 chunk，884736 个 raw id"),
        ("lightComputePacked", "sectionMeta、paletteData、storage"),
        ("lightComputeDomain", "5×5 chunk，2457600 个 raw id"),
        (
            "lightComputeDomainPacked",
            "frameMeta、paletteData、storage、frameLens",
        ),
    ];
    let domain_output_bytes = 9 * (49_152 + 49_152 + 48);
    assert_eq!(domain_output_bytes, 885_168);
    say(
        "🧳",
        format!(
            "桥接行李：{} 套光照 ABI，域输出 {domain_output_bytes} B，外加 {} 份 JSON。",
            light_abis.len(),
            硬盘.file_count()
        ),
    );

    // 你在生成三小
    chapter("🌋", "你在生成三小");

    // 当然，喷了这么多，这个 Mod 有没有效果呢？
    // 🎞️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/QQ20261127-213637.gif
    // > 来自作者自己的视频
    let authors_own_video = "https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/QQ20261127-213637.gif";
    say("🎞️", format!("来自作者自己的视频：{authors_own_video}"));

    // 这个生成速度和质量你是怎么绷住并发出来的。
    // 这熵池质量堪比不会用 Vim 的人尝试退出 Vim 拉屎出来的文件。
    // 🧵 并发：https://zh.wikipedia.org/wiki/并发控制
    // 🌡️ 熵池：https://en.wikipedia.org/wiki/Heat_death_of_the_universe
    // 🚪 https://stackoverflow.com/questions/11828270/how-do-i-exit-the-vim-editor
    let 不会退出Vim的人 = ["q", "quit", "exit", "help", "啊啊啊", "Esc", ":", "救命"];
    let 熵池 = 不会退出Vim的人.concat();
    say("⌨️", format!("[熵池比喻] {熵池}。你在生成三小？"));

    // 降临派的旷世神作 Horizon
    chapter("🛸", "降临派的旷世神作 Horizon");

    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/image-9.webp
    let homepage = [
        "Minecraft: Java Edition 26.3 · Written in Rust",
        "The same world you know, rebuilt in Rust.",
        "3× the frame rate.",
    ];
    for slogan in homepage {
        say("✨", format!("[官网宣传] {slogan}"));
    }
    let screenshot_advertisement = [("Horizon", 150), ("Standard Launcher", 50)];

    // 可能很多人的大脑不太正常，认为 Java 版 Minecraft 优化问题的罪魁祸首是 Java，
    // 然后使用不知道从哪多出来的 Claude 周限做出来了这个屎，
    // 并且在社交媒体被吹得天花乱坠，仿佛性能已经给 Java 版 Minecraft 一脚踢飞了。
    // 🏝️ Java：https://zh.wikipedia.org/wiki/爪哇岛
    let 罪魁祸首 = "Java";
    let 不知道从哪多出来的Claude周限 = "全部投入重写";
    let 社交媒体结论 = "Rust 版已经给 Java 版一脚踢飞了";
    say("📢", 社交媒体结论);

    // 这就是网上的野狗们对 Java 的歧视的具象化体现，
    // 仿佛什么东西用 Rust 重写一遍就马上就是一个质的飞跃了。
    // 但是我他妈告诉你：在实际场景上，Horizon 打不过 Sodium。
    // 🧂 Sodium：https://zh.wikipedia.org/wiki/钠
    let sodium = "🧂 钠";

    // 天坑乱斗 Benchmark
    chapter("📉", "天坑乱斗 Benchmark");

    // 📊 以下逐项抄录原文 figure 中的三条曲线，每条 57 个 FPS 样本。
    // 场景：天坑乱斗挂机。后面算的是这些样本的统计量，不是在本机跑 Minecraft。
    let benchmark_scene = "天坑乱斗里挂机";
    let series = [
        FpsSeries {
            name: "Horizon (Vulkan)",
            samples: [
                368, 358, 343, 344, 353, 366, 371, 370, 379, 375, 377, 381, 367, 384, 380, 372,
                364, 369, 368, 380, 372, 373, 389, 381, 373, 381, 390, 406, 400, 385, 369, 375,
                398, 417, 411, 425, 421, 412, 408, 409, 425, 429, 433, 423, 410, 424, 429, 448,
                449, 474, 540, 531, 585, 545, 524, 541, 609,
            ],
        },
        FpsSeries {
            name: "Vanilla 26.3 JIT (OpenGL)",
            samples: [
                478, 488, 502, 552, 557, 556, 550, 554, 569, 561, 568, 569, 549, 542, 556, 558,
                547, 565, 574, 554, 561, 575, 575, 582, 587, 556, 548, 555, 541, 543, 536, 515,
                525, 519, 537, 536, 530, 533, 534, 537, 537, 549, 555, 557, 553, 560, 558, 560,
                550, 553, 569, 565, 563, 566, 588, 580, 580,
            ],
        },
        FpsSeries {
            name: "Fabric 26.3 + Sodium JIT (Vulkan)",
            samples: [
                1103, 1067, 1148, 1153, 1131, 1104, 1102, 1110, 1148, 1019, 1027, 1051, 1090, 1107,
                1081, 1124, 1174, 1147, 1047, 1058, 1068, 1049, 1071, 1079, 1090, 1075, 1066, 1078,
                1015, 1072, 1041, 1033, 1044, 834, 1018, 1033, 1013, 1005, 991, 974, 1006, 1053,
                1009, 1009, 1008, 1000, 986, 961, 982, 1024, 1070, 1020, 996, 993, 981, 937, 936,
            ],
        },
    ];
    say(
        "📍",
        format!(
            "原文场景：{benchmark_scene}。原图纵轴：0–1200 FPS。两条 Vulkan、一条 OpenGL；这不是只改变语言的对照实验。"
        ),
    );
    for line in &series {
        line.print();
    }

    // 🦀 先别光看名字里有没有 Rust，把三条线放在一张图上。
    let [horizon_fps, vanilla_fps, sodium_fps] = &series;
    let sodium_wins = sodium_fps
        .samples
        .iter()
        .zip(horizon_fps.samples.iter())
        .filter(|(sodium, horizon)| sodium > horizon)
        .count();
    assert_eq!(sodium_wins, 57);
    let vanilla_wins = vanilla_fps
        .samples
        .iter()
        .zip(horizon_fps.samples.iter())
        .filter(|(vanilla, horizon)| vanilla > horizon)
        .count();
    assert_eq!(vanilla_wins, 55);
    say(
        "🧂",
        format!(
            "原文这 57 个对应样本中，Vanilla {vanilla_wins}/57、Sodium {sodium_wins}/57 领先 Horizon；样本均值分别约为它的 {:.2}、{:.2} 倍。",
            vanilla_fps.mean() / horizon_fps.mean(),
            sodium_fps.mean() / horizon_fps.mean(),
        ),
    );

    // 哦你问我场景是什么，场景是在天坑乱斗里挂机。
    // 什么？你说这不是场景？那你告诉我还有什么场景，玩大型整合包吗？
    let 观众 = "这也算场景？你怎么不测大型整合包？";
    say("🤔", 观众);

    // 遗憾的是你的 Rust 版方块人已经给整合包和 Mod 生态抛弃了，
    // 不测试这个还能测试什么？你告诉我这个东西还有什么应用场景？
    let 想玩的东西 = ["大型整合包", "现有的 Mod 生态"];
    for wish in 想玩的东西 {
        let can_play = horizon.mod_ecosystem;
        if !can_play {
            say("🥀", format!("{wish}：你的 Rust 版方块人未能入席。"));
        }
    }

    // 行了各位别浪费 Token 了，洗洗睡吧，
    // 用另一种语言重写 Minecraft 的任何东西都无法带来质的飞跃。
    // 🖼️ https://cubk.cn/posts/stop-rewriting-minecraft-stuff-with-llm/images/AD854B239581B01A86C052AF62B1B8DB.webp
    let 继续烧的Token = 0;
    say(
        "🛏️",
        "行了各位别浪费 Token 了，洗洗睡吧，用另一种语言重写 Minecraft 的任何东西都无法带来质的飞跃。",
    );
}
