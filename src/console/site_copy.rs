use laravel::console::{Console, command};

/// 把首页/帮助/页脚文案更新为当前 COGS-RS 版本（保留其他 settings 不变）。
#[command("cogs:site-copy")]
pub async fn site_copy(console: &mut Console) -> laravel::Result<()> {
    crate::site_copy::apply().await?;
    console.info("站点文案已更新：自豪地采用 Laravel Rust。");
    Ok(())
}
