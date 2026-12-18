# 🦀 别他妈使用 Rust 重写 Minecraft 的东西了.rs

原文让你别重写，你把原文重写了。

从 **[src/main.rs](src/main.rs)** 第一行往下读：2026 大炼钢、语言天梯图与勘误、JIT、CoreSwap 宣传、JSON 传话太监、JNI 过海关、冒烟测试、Horizon，最后请钠上桌。中文注释沿着原文讲，Rust 负责把每个包袱演出来。

```sh
cargo run --offline
```

这是一个可以编译运行的伪 Rust 项目。运行时的配音、角色和道具放在 [src/__runtime_stubs.rs](src/__runtime_stubs.rs)；JSON 写入发生在内存道具里。结尾完整保留原文三条各 57 个 FPS 样本，打印均值、范围和走势，数据来自原文，不是本项目实测。

改编自 cubk 的[《别他妈使用 Rust 重写 Minecraft 的东西了》](https://cubk.cn/articles/stop-rewriting-minecraft-stuff-with-llm)（2026-11-27）。正文包含原文折叠旧段落及修订说明，配图以原站链接标注；吐槽和结论按原文叙事保留。Fortran 勘误另见 [Roope Kajoluoto 的说明](https://roopekj.github.io/blog/2025/02/16/fortran-out-here-impressing.html)。

## 授权

本项目原创的 Rust 代码和新增内容以 **CC0 1.0 Universal** 贡献至公共领域，完整法律文本见 [LICENSE](LICENSE)。文中对 cubk 原文的引用、改编表达及其 benchmark 数据注明来源，但不由本仓库重新授权；相应权利归原作者所有。配图仅链接回原站，本仓库不包含原站图片。完整项目朗读音频是保存在 `artifacts/` 的本地试听文件，不提交到仓库。
