use agent::llm::semaphore::get_semaphore;

use time::{UtcOffset, macros::format_description};
use tokio::task::JoinSet;
use tracing::{Instrument, Level};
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
    let prompts = vec![
        "用三句话解释 Rust 的所有权机制？",
        "什么是异步编程，和多线程有什么区别？",
        "解释一下 TCP 三次握手的过程？",
        "用简单的话说明什么是大语言模型？",
        "Rust 中 Arc 和 Rc 的区别是什么？",
        "什么是 RAG？为什么 AI 应用里常用它？",
        "解释 HTTP 和 HTTPS 的区别？",
        "什么是死锁，怎么避免？",
        "用生活比喻解释什么是递归？",
        "为什么说 Rust 没有 GC 但内存还是安全的？",
    ];
    let mut set = JoinSet::new();

    for (index, prompt) in prompts.into_iter().enumerate() {
        let span = tracing::info_span!("Chat", prompt = prompt);
        set.spawn(
            async move {
                // tracing::info!("\n\n{prompt}");
                // 请求信号量许可，请求到就往下执行，否则就在此等待
                let permit = get_semaphore().acquire().await?;
                let output = format!("permit: {}", index + 1);
                // 模拟请求，如果想要查看真实请求，请打开下面的请求函数
                // let output = chat_stream_with_retry(
                //     DEEPSEEK_MODEL_FLASH,
                //     Some("你是一个全能小助手！".into()),
                //     prompt,
                // )
                // .await?;
                // tracing::info!("{}", output);
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                drop(permit);
                Ok::<_, anyhow::Error>((prompt, output))
            }
            .instrument(span),
        );
    }

    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok((prompt, result))) => {
                tracing::info!("{} -> {}", prompt, result);
            }
            Ok(Err(err)) => {
                tracing::error!("Task panicked: {}", err);
            }
            Err(err) => {
                tracing::error!("Task panicked: {}", err);
            }
        }
    }
    println!("----------------------------------------------------");
    Ok(())
}
