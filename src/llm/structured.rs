use async_openai::types::chat::{
    ChatCompletionRequestMessage, ChatCompletionRequestSystemMessageArgs,
    ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs, ResponseFormat,
    ResponseFormatJsonSchema,
};

use crate::models::action_plan::ActionPlan;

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
/// * `anyhow::Result<ActionPlan>` - 完成后的响应内容
pub async fn chat_complete_with_structured_output(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> anyhow::Result<ActionPlan> {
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
    // 添加以下格式化输出
    let schema = schemars::schema_for!(ActionPlan);
    let schema_json = schema.as_value().clone();
    let format_setting = ResponseFormat::JsonSchema {
        json_schema: ResponseFormatJsonSchema {
            description: Some(
                "A step-by-step agent action plan with diffifulty and time estimated".into(),
            ),
            name: "action_plan".into(),
            schema: schema_json,
            strict: Some(true),
        },
    };

    // 构建请求，并指定返回 token 数
    let request = CreateChatCompletionRequestArgs::default()
        .model(model)
        .messages(messages)
        .response_format(format_setting)
        .max_tokens(2048_u32)
        .build()?;

    // 发送请求并获取响应
    let response = client.chat().create(request).await?;

    // 打印输出
    tracing::info!("Response: {:#?}", response);
    let plan: ActionPlan = response
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .ok_or_else(|| anyhow::anyhow!("No content in response"))
        .and_then(|s| serde_json::from_str(&s).map_err(Into::into))?;
    Ok(plan)
}
