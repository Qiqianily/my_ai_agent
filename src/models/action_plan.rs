use schemars::JsonSchema;

/// add JsonSchema
#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct ActionPlan {
    pub goal: String,           // The goal of the action plan
    pub steps: Vec<ActionStep>, // The steps to take to achieve the goal
    pub difficulty: Difficulty, // The difficulty of the action plan
    pub estimated_minutes: u32, // The estimated time in minutes to complete the action plan
}

#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub struct ActionStep {
    pub index: u8,                 // The index of the step
    pub description: String,       // The description of the step
    pub tool_hint: Option<String>, // The tool hint for the step
}

#[derive(Debug, serde::Deserialize, serde::Serialize, JsonSchema)]
pub enum Difficulty {
    Easy,   // Easy difficulty
    Medium, // Medium difficulty
    Hard,   // Hard difficulty
}
