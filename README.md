# dragon2-rs

DRAGON2 宇宙线传播模型求解器的 Rust 重构。本仓库是 [APP-CR-002](https://github.com/chongze-han/APP-CR-002) 中以 git submodule 挂载的代码仓库，挂载路径为 `experiments/EXP-001-CORE`。

## 依赖

- Rust 1.85+（稳定版，edition 2024）
- GSL（GNU Scientific Library）2.7 及以上，含开发头文件（如 Arch 的 `gsl`、Debian 的 `libgsl-dev`）

## 构建与测试

```bash
cargo build --release
cargo test
```

## 许可

本项目以 GPL-3.0-or-later 发布，见 [LICENSE](LICENSE)。原因是依赖 [GSL](https://www.gnu.org/software/gsl/)（GNU 通用公共许可证第 3 版），与其链接的衍生作品需同样以 GPL 授权。
