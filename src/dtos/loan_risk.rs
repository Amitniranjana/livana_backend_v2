use serde::{Deserialize, Serialize};

// ─── Issue 94: Bank Statement Analysis DTOs ────────────────────────────────

/// Response body for a completed bank-statement analysis
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BankStatementAnalysisResponse {
    pub id: uuid::Uuid,
    pub zero_deposit_id: uuid::Uuid,

    pub avg_monthly_credit: Option<f64>,
    pub avg_monthly_debit: Option<f64>,
    pub net_monthly_cashflow: Option<f64>,
    pub salary_credit_count: Option<i32>,
    pub irregular_credit_flag: bool,
    pub bounced_cheque_count: i32,
    pub high_debt_load_flag: bool,

    pub debt_to_income_ratio: Option<f64>,
    pub cash_flow_stability_score: Option<f64>,

    /// Array of flag strings: ["BOUNCED_CHEQUE", "IRREGULAR_INCOME", ...]
    pub flags: serde_json::Value,

    pub statement_url: Option<String>,
    pub analysis_version: String,
    pub analyzed_at: chrono::DateTime<chrono::Utc>,
}

// ─── Issue 93: Risk Score DTOs ────────────────────────────────────────────

/// A single weighted factor that contributed to the risk score
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScoreFactor {
    /// Machine-readable signal code, e.g. "BOUNCED_CHEQUE"
    pub code: String,
    /// Human-readable label, e.g. "Bounced cheques detected"
    pub label: String,
    /// Detailed explanation for display/compliance
    pub detail: String,
    /// Direction: "POSITIVE" or "NEGATIVE" impact on risk
    pub direction: String,
    /// Weight of this factor in the final score (0.0–1.0)
    pub weight: f64,
}

/// Response body for a risk score
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoanRiskScoreResponse {
    pub id: uuid::Uuid,
    pub zero_deposit_id: uuid::Uuid,

    /// 0.0 (very safe) to 1.0 (very likely to default)
    pub probability_of_default: f64,
    /// "LOW" | "MEDIUM" | "HIGH" | "VERY_HIGH"
    pub risk_tier: String,

    pub income_stability_score: Option<f64>,
    pub cashflow_score: Option<f64>,
    pub emi_burden_score: Option<f64>,

    pub score_factors: Vec<ScoreFactor>,

    pub model_version: String,
    pub scored_at: chrono::DateTime<chrono::Utc>,
}

// ─── Issue 95: Decision Reason DTOs ────────────────────────────────────────

/// One structured reason attached to an approve / reject decision
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DecisionReason {
    /// Machine code: e.g. "HIGH_RISK_SCORE", "BOUNCED_CHEQUES", "ADMIN_OVERRIDE"
    pub code: String,
    /// Short human label shown in the UI
    pub label: String,
    /// Full human-readable explanation (required for RBI compliance)
    pub detail: String,
}

/// Request body extensions for approve / reject that include decision_reasons
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct DecisionReasonsPayload {
    /// Structured reasons list. May be empty for legacy callers (defaults to auto-derived reasons).
    #[serde(default)]
    pub decision_reasons: Vec<DecisionReason>,
}

// ─── Issue 98: Pre-default At-Risk Loans DTOs ──────────────────────────────

/// Query parameters for GET /api/admin/loans/at-risk
#[derive(Debug, Deserialize)]
pub struct AtRiskLoansQuery {
    /// Minimum pre-default risk score (0.0–1.0). Defaults to 0.30.
    pub min_risk_score: Option<f64>,
    /// Optional risk level filter: "WATCH" | "HIGH" | "CRITICAL" | "LOW"
    pub risk_level: Option<String>,
    /// Page size (default 50, max 200).
    pub limit: Option<i64>,
    /// Page offset (default 0).
    pub offset: Option<i64>,
}

/// Early-warning behavioural signal contributing to pre-default flagging.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EarlyWarningSignal {
    pub code: String,
    pub label: String,
    pub detail: String,
    pub severity: String,
    pub weight: f64,
}

/// One tenant/loan surfaced by GET /api/admin/loans/at-risk.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AtRiskLoanItem {
    pub zero_deposit_id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub property_id: Option<uuid::Uuid>,
    pub tenant_name: String,
    pub tenant_email: Option<String>,
    pub tenant_phone: Option<String>,
    pub status: String,
    pub monthly_rent: f64,
    pub monthly_income: f64,

    /// 0.0 (safe) to 1.0 (very likely to miss upcoming rent)
    pub pre_default_risk_score: f64,
    /// "LOW" | "WATCH" | "HIGH" | "CRITICAL"
    pub risk_level: String,
    /// "sufficient" (>=2 historical installments) or "insufficient_history"
    pub data_sufficiency: String,
    pub signals: Vec<EarlyWarningSignal>,

    pub total_installments: i64,
    pub paid_installments: i64,
    pub late_paid_installments: i64,
    pub overdue_or_missed_count: i64,
    pub partial_payment_count: i64,
    pub avg_days_late: f64,
    pub next_due_date: Option<chrono::NaiveDate>,
    pub next_due_amount: Option<f64>,
    pub autopay_status: Option<String>,
    pub underwriting_risk_tier: Option<String>,
    pub unanswered_nudges_48h: i64,
}
