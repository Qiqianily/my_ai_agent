use async_openai::types::chat::{
    ChatCompletionRequestMessage, ChatCompletionRequestSystemMessageArgs,
    ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs, ResponseFormat,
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
pub async fn chat_complete_with_structured_output_ds(
    model: &str,
    prompt: &str,
) -> anyhow::Result<ActionPlan> {
    // 创建 client
    let client = async_openai::Client::new();

    let messages: Vec<ChatCompletionRequestMessage> = vec![
        ChatCompletionRequestSystemMessageArgs::default()
            .content(build_system_prompt_deepseek())
            .build()?
            .into(),
        ChatCompletionRequestUserMessageArgs::default()
            .content(prompt)
            .build()?
            .into(),
    ];
    // 添加以下格式化输出
    let format_setting = ResponseFormat::JsonObject;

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

fn build_system_prompt_deepseek() -> String {
    let schema = schemars::schema_for!(ActionPlan);
    let schema_str = serde_json::to_string_pretty(&schema).unwrap();
    let prompt = format!(
        "You are a planning assistant. Analyze the user's request and respond with a JSON object.The output must be a valid JSON that strictly conforms to this JSON Schema:\n\n{}\n\n
        Rules:\n
        - Output ONLY the raw JSON object, no markdown fences,no explanations
        - All required fields must be present in the output
        - `difficulty` must be one of `Easy`, `Medium`, `Hard`
        - `steps` must be a non-empty array of strings
        - Respond with JSON only
        - Respond in Chinese
        ",
        schema_str
    );
    prompt
}
