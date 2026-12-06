use agent::{constants::DEEPSEEK_MODEL_FLASH, llm::stream::chat_complete_with_stream};
use futures::StreamExt as _;
use time::{UtcOffset, macros::format_description};
use tracing::Level;
use tracing_subscriber::fmt::time::OffsetTime;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载环境变量
    dotenvy::dotenv()?;
    // 创建一个固定的 UTC+8 偏移量
    let beijing_offset = UtcOffset::from_hms(8, 0, 0).expect("Invalid offset");
    // 定义时间格式
    let time_format =
        format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]");
    // 使用 OffsetTime 组合偏移量和格式
    let timer = OffsetTime::new(beijing_offset, time_format);
    // 初始化日志订阅者
    let subscriber = tracing_subscriber::fmt::Subscriber::builder()
        .with_timer(timer)
        .with_max_level(Level::DEBUG)
        .finish();
    // 设置全局日志订阅者
    tracing::subscriber::set_global_default(subscriber)?;
    // 调用 chat_complete 函数
    let s = chat_complete_with_stream(
        DEEPSEEK_MODEL_FLASH,
        Some("你是一个全能小助手"),
        "来自中国古代老子的《道德经》中，第一章的内容是什么？",
    );
    // 固定到桟内存中
    futures::pin_mut!(s);
    let mut output = String::new();
    while let Some(result) = s.next().await {
        match result {
            Ok(chunk) => {
                output.push_str(&chunk);
                print!("{}", chunk);
            }
            Err(err) => {
                tracing::error!("\nError while streaming:{}", err);
                return Err(err);
            }
        }
    }
    // 打印结果
    println!("\nResult: {}", output);
    println!("----------------------------------------------------");
    Ok(())
}
