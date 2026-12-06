use async_openai::types::chat::{
    ChatCompletionRequestMessage, ChatCompletionRequestSystemMessageArgs,
    ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs,
};
use async_stream::stream;
use futures::{Stream, StreamExt};

/// 调用 OpenAI API 完成聊天请求
///
/// # Arguments
///
/// * `model` - 模型名称
/// * `system` - 系统提示
/// * `prompt` - 用户提示
///
/// # Returns
///
/// * `anyhow::Result<String>` - 完成后的响应内容
pub fn chat_complete_with_stream(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> impl Stream<Item = anyhow::Result<String>> {
    // stream 是一个宏，用于创建异步流
    stream! {
        // 创建 client
        let client = async_openai::Client::new();

        let mut messages: Vec<ChatCompletionRequestMessage> = Vec::new();
        // 添加 system message
        if let Some(system) = system {
            messages.push(
                ChatCompletionRequestSystemMessageArgs::default()
                    .content(system)
                    .build()?
                    .into(),
            );
        }
        // 添加 user message
        messages.push(
            ChatCompletionRequestUserMessageArgs::default()
                .content(prompt)
                .build()?
                .into(),
        );
        // 构建请求，并指定返回 token 数
        let request = CreateChatCompletionRequestArgs::default()
            .model(model)
            .messages(messages)
            .max_tokens(2048_u32)
            .build()?;

        // 发送请求并获取响应流
        let mut stream = client.chat().create_stream(request).await?;
        // 遍历响应流，将每个 chunk 转换为字符串并返回
        while let Some(response_result) = stream.next().await {
            match response_result {
                Ok(chunk) => {
                    if let Some(choice) = chunk.choices.first()
                        && let Some(new_text) = &choice.delta.content
                    {
                        yield Ok(new_text.clone());
                    }
                }
                Err(err) => {
                    yield Err(err.into());
                }
            }
        }
    }
}
