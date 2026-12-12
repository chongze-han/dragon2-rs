//! DRAGON2 宇宙线传播模型求解器的 Rust 重构。
//!
//! 目前仅接入 GSL（GNU Scientific Library）以确认构建链路可用。

/// 用 GSL 计算 Gamma 函数值，作为链接自检。
pub fn gamma(x: f64) -> f64 {
    rgsl::gamma_beta::gamma::gamma(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_of_five_is_twenty_four() {
        assert!((gamma(5.0) - 24.0).abs() < 1e-12);
    }

    #[test]
    fn gamma_of_half_is_sqrt_pi() {
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt()).abs() < 1e-12);
    }
}