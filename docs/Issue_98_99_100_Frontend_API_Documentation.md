# Livana Backend — Issues 98, 99 & 100 Frontend Integration Guide

This guide documents the Admin Dashboard & Notification APIs for:
- **Issue 98**: Predictive Default-Risk Flagging (Pre-Default At-Risk Tenants)
- **Issue 99**: Personalized Reminder Nudge Optimization (A/B Testing + Past-Response Heuristic)
- **Issue 100**: Collections Queue Smart Prioritization

> **Authentication**: All endpoints in this guide require an **Admin JWT Token** (`admin_auth_guard`):
> ```http
> Authorization: Bearer <admin_jwt_token>
> Content-Type: application/json
> ```

---

## Issue 98 — Predictive Default-Risk Flagging (Pre-Default)

Surfaces active, **non-defaulted** tenants showing early behavioural warning signs of missing upcoming rent.

> **Phase Note**: Currently runs on `v1-rule-based` (`phase: "v1_heuristic_pre_default"`). Designed to swap in a trained ML model in a later phase once multi-month repayment history accumulates. Items include `data_sufficiency` so the UI can distinguish tenants with `>= 2` historical installments from newer accounts.

### `GET /api/admin/loans/at-risk`

#### Query Parameters
| Parameter | Type | Required | Default | Description |
|---|---|---|---|---|
| `min_risk_score` | `number` (`0.0`–`1.0`) | No | `0.30` | Minimum `pre_default_risk_score` threshold. Pass `0.0` to list all evaluated active loans. |
| `risk_level` | `string` | No | — | Filter by tier: `LOW` \| `WATCH` \| `HIGH` \| `CRITICAL`. |
| `limit` | `integer` | No | `50` | Page size (`1`–`200`). |
| `offset` | `integer` | No | `0` | Pagination offset. |

#### Example Request
```http
GET /api/admin/loans/at-risk?min_risk_score=0.30&limit=25&offset=0
Authorization: Bearer <admin_jwt_token>
```

#### Response (`200 OK`)
```json
{
  "success": true,
  "phase": "v1_heuristic_pre_default",
  "model_version": "v1-rule-based",
  "ml_upgrade_note": "Later-phase ML model pending sufficient multi-month repayment history.",
  "summary": {
    "total_evaluated": 42,
    "total_flagged": 6,
    "returned_count": 6,
    "insufficient_history_count": 14
  },
  "data": [
    {
      "zero_deposit_id": "c7a8e124-7f12-482a-a92c-5df189012345",
      "user_id": "123e4567-e89b-12d3-a456-426614174000",
      "property_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d",
      "tenant_name": "Rohan Sharma",
      "tenant_email": "rohan.sharma@example.com",
      "tenant_phone": "+919876543210",
      "status": "disbursed",
      "monthly_rent": 25000.0,
      "monthly_income": 52000.0,
      "pre_default_risk_score": 0.65,
      "risk_level": "HIGH",
      "data_sufficiency": "sufficient",
      "signals": [
        {
          "code": "REPEATED_LATE_PAYMENTS",
          "label": "Repeated late rent payments",
          "detail": "2 of 3 paid installments were settled after the due date (avg 4.5 days late).",
          "severity": "HIGH",
          "weight": 0.25
        },
        {
          "code": "AUTOPAY_MANDATE_FAILED",
          "label": "Autopay mandate failed",
          "detail": "Tenant's UPI Autopay / NACH mandate is in failed state, increasing missed-rent risk.",
          "severity": "HIGH",
          "weight": 0.2
        },
        {
          "code": "TIGHT_RENT_TO_INCOME",
          "label": "High rent-to-income ratio",
          "detail": "Monthly rent consumes 48% of declared monthly income (>45% threshold).",
          "severity": "LOW",
          "weight": 0.1
        }
      ],
      "total_installments": 6,
      "paid_installments": 3,
      "late_paid_installments": 2,
      "overdue_or_missed_count": 0,
      "partial_payment_count": 0,
      "avg_days_late": 4.5,
      "next_due_date": "2026-12-20",
      "next_due_amount": 25000.0,
      "autopay_status": "failed",
      "underwriting_risk_tier": "MEDIUM",
      "unanswered_nudges_48h": 1
    }
  ]
}
```

#### Risk Levels & Thresholds
| `risk_level` | Score Range | Suggested UI Badge |
|---|---|---|
| `CRITICAL` | `>= 0.75` | Red |
| `HIGH` | `0.55` – `0.749` | Orange / Deep Red |
| `WATCH` | `0.30` – `0.549` | Amber / Yellow |
| `LOW` | `< 0.30` | Green / Neutral |

#### Early-Warning Signal Codes
| Code | Severity | Trigger |
|---|---|---|
| `UNPAID_DUE_INSTALLMENT` | `HIGH` | 1+ installments overdue or pending past due date. |
| `REPEATED_LATE_PAYMENTS` | `HIGH` | `>= 2` late paid installments, or `>= 50%` of paid installments (`>= 2` paid) were late. |
| `LATE_PAYMENT_TREND` | `MEDIUM` | Single late paid installment. |
| `PARTIAL_PAYMENT_PATTERN` | `MEDIUM` | Paid installment(s) where `amount_paid < amount_due`. |
| `AUTOPAY_MANDATE_FAILED` | `HIGH` | Latest UPI Autopay / NACH mandate status is `failed`. |
| `UNRESPONSIVE_TO_REMINDERS` | `MEDIUM` / `LOW` | Nudge(s) sent `> 48h` ago still `pending`. |
| `ELEVATED_UNDERWRITING_RISK` | `MEDIUM` | Origination risk tier `HIGH` / `VERY_HIGH`, `PoD >= 0.50`, or bounced cheques `> 0`. |
| `TIGHT_RENT_TO_INCOME` | `LOW` | `monthly_rent / monthly_income > 0.45`. |
| `UPCOMING_DUE_SOON` | `MEDIUM` | Next installment due within `0–5` days alongside other risk indicators. |

---

## Issue 99 — Personalized Reminder Nudge Optimization

Extends rent/repayment reminders with rule-based A/B experimentation and per-tenant past-response channel optimization.

> **Feature Flag**: Controlled on the backend by `NUDGE_EXPERIMENTS_ENABLED=true`.
> - When `false` / unset, strategy always resolves to `legacy_default` (`channel: "push"`, `timing_offset_hours: 0`, `is_legacy: true`).
> - When `true` and an active experiment exists, tenants are deterministically bucketed via `hash(tenant_id, experiment_id)` (`selection_reason: "experiment_ab"`).
> - When `true` and no experiment is active, the engine checks `nudge_reminder_logs` for that tenant and picks the highest-converting channel (`selection_reason: "past_response_heuristic"`) once `>= 2` sends and `>= 1` positive outcome exist.

### 1. Create Experiment — `POST /api/admin/notifications/experiments`

#### Request Body
```json
{
  "name": "December Rent Reminder Channel Test",
  "description": "Compare in-app push vs early SMS reminder",
  "is_active": true,
  "variants": [
    {
      "key": "control_push",
      "channel": "push",
      "timing_offset_hours": 0,
      "description": "Standard on-time push"
    },
    {
      "key": "sms_early_24h",
      "channel": "sms",
      "timing_offset_hours": -24,
      "description": "SMS 24h before scheduled time"
    }
  ]
}
```
- Allowed `channel` values: `"sms"` | `"push"` | `"call"` | `"email"`.
- `timing_offset_hours`: negative = earlier, positive = later.

#### Response (`200 OK`)
```json
{
  "success": true,
  "data": {
    "id": "8e1d9b76-4c32-4a9b-9c2d-112233445566",
    "name": "December Rent Reminder Channel Test",
    "description": "Compare in-app push vs early SMS reminder",
    "is_active": true,
    "variants": [
      {
        "key": "control_push",
        "channel": "push",
        "timing_offset_hours": 0,
        "description": "Standard on-time push"
      },
      {
        "key": "sms_early_24h",
        "channel": "sms",
        "timing_offset_hours": -24,
        "description": "SMS 24h before scheduled time"
      }
    ],
    "created_at": "2026-12-15T13:00:00Z",
    "updated_at": "2026-12-15T13:00:00Z"
  }
}
```
> Returns `400 Bad Request` if `variants` is empty or contains an invalid `channel`.

---

### 2. List Experiments — `GET /api/admin/notifications/experiments`

#### Response (`200 OK`)
```json
{
  "success": true,
  "data": [
    {
      "id": "8e1d9b76-4c32-4a9b-9c2d-112233445566",
      "name": "December Rent Reminder Channel Test",
      "description": "Compare in-app push vs early SMS reminder",
      "is_active": true,
      "variants": [],
      "created_at": "2026-12-15T13:00:00Z",
      "updated_at": "2026-12-15T13:00:00Z"
    }
  ]
}
```

---

### 3. Activate / Pause / Update Experiment — `PATCH /api/admin/notifications/experiments/{id}`

#### Request Body
```json
{
  "is_active": false,
  "description": "Paused after Phase 1 test"
}
```
*(Both fields are optional.)*

#### Response (`200 OK`)
Returns the updated `ExperimentResponse` inside `{ "success": true, "data": ... }`. Returns `404 Not Found` if `id` does not exist.

---

### 4. View Experiment Results — `GET /api/admin/notifications/experiments/{id}/results`

#### Response (`200 OK`)
```json
{
  "success": true,
  "data": {
    "experiment_id": "8e1d9b76-4c32-4a9b-9c2d-112233445566",
    "experiment_name": "December Rent Reminder Channel Test",
    "is_active": true,
    "total_sent": 120,
    "variants": [
      {
        "variant_key": "control_push",
        "channel": "push",
        "sent_count": 60,
        "delivered_count": 10,
        "opened_count": 18,
        "paid_count": 22,
        "payment_conversion_rate": 0.3667,
        "avg_paid_within_hours": 14.5
      },
      {
        "variant_key": "sms_early_24h",
        "channel": "sms",
        "sent_count": 60,
        "delivered_count": 48,
        "opened_count": 0,
        "paid_count": 31,
        "payment_conversion_rate": 0.5167,
        "avg_paid_within_hours": 9.2
      }
    ]
  }
}
```

---

### 5. Preview Tenant Strategy — `GET /api/admin/notifications/nudge/strategy/{tenant_id}`

Inspect which channel and timing offset a tenant currently resolves to without sending a reminder.

#### Response (`200 OK`)
```json
{
  "success": true,
  "data": {
    "tenant_id": "123e4567-e89b-12d3-a456-426614174000",
    "experiment_id": "8e1d9b76-4c32-4a9b-9c2d-112233445566",
    "variant_key": "sms_early_24h",
    "channel": "sms",
    "timing_offset_hours": -24,
    "is_legacy": false,
    "selection_reason": "experiment_ab"
  }
}
```
Possible `selection_reason` values:
- `"experiment_ab"` — assigned to an active A/B experiment variant
- `"past_response_heuristic"` — chosen from tenant's historical `nudge_reminder_logs` performance
- `"legacy_default"` — default `push` channel (`timing_offset_hours: 0`)

---

### 6. Send Reminder Nudge — `POST /api/admin/notifications/nudge`

Resolves the tenant's strategy, dispatches the reminder (inserts an in-app `payment_reminder` notification when `channel == "push"`, logs stub dispatch for `sms`/`call`/`email`), and records a row in `nudge_reminder_logs`.

#### Request Body
```json
{
  "tenant_id": "123e4567-e89b-12d3-a456-426614174000",
  "zero_deposit_id": "c7a8e124-7f12-482a-a92c-5df189012345",
  "message": "Friendly reminder: your monthly rent installment of ₹25,000 is due soon."
}
```
*(Both `zero_deposit_id` and `message` are optional.)*

#### Response (`200 OK`)
```json
{
  "success": true,
  "data": {
    "log_id": "a1b2c3d4-e5f6-4789-abcd-0123456789ef",
    "strategy": {
      "tenant_id": "123e4567-e89b-12d3-a456-426614174000",
      "experiment_id": "8e1d9b76-4c32-4a9b-9c2d-112233445566",
      "variant_key": "sms_early_24h",
      "channel": "sms",
      "timing_offset_hours": -24,
      "is_legacy": false,
      "selection_reason": "experiment_ab"
    }
  }
}
```

---

### 7. Update Nudge Outcome — `PATCH /api/admin/notifications/nudge/{log_id}/outcome`

Manually record delivery, open, or payment outcomes (for example, from an SMS/IVR delivery callback).

> **Automatic Attribution**:
> - When a tenant marks a `payment_reminder` notification as read (`PATCH /api/v1/notifications/{id}/read`), the most recent `push` nudge log within 7 days is automatically marked `"opened"`.
> - When `POST /api/v1/zero-deposit/webhook/repayment-status` receives `"paid"` / `"success"`, recent nudge logs (within 7 days) for that `zero_deposit_id` are automatically marked `"paid"` with `paid_within_hours` computed.

#### Request Body
```json
{
  "outcome": "paid",
  "paid_at": "2026-12-15T14:30:00Z"
}
```
- Allowed `outcome` values: `"delivered"` | `"opened"` | `"paid"`.
- `paid_at` is optional (defaults to current UTC timestamp when `outcome == "paid"`).

#### Response (`200 OK`)
```json
{
  "success": true,
  "message": "Nudge outcome updated"
}
```

---

## Issue 100 — Collections Queue Smart Prioritization

Returns the defaulted-loans collections queue (`is_defaulted = true`) sorted descending by urgency/recovery score instead of creation date alone.

### `GET /api/admin/loans/defaults/prioritized`

#### Query Parameters
| Parameter | Type | Required | Default | Description |
|---|---|---|---|---|
| `status` | `string` | No | — | Optional filter on `zero_deposits.status` (e.g. `blocked`, `disbursed`). |
| `limit` | `integer` | No | `50` | Page size (`1`–`200`). |
| `offset` | `integer` | No | `0` | Pagination offset (applied **after** score sorting). |

#### Example Request
```http
GET /api/admin/loans/defaults/prioritized?limit=50&offset=0
Authorization: Bearer <admin_jwt_token>
```

#### Response (`200 OK`)
```json
{
  "success": true,
  "count": 2,
  "scorer": "heuristic_v1",
  "scorer_formula": "days_overdue × outstanding_amount",
  "data": [
    {
      "zero_deposit_id": "d4e5f6a7-1111-2222-3333-444455556666",
      "user_id": "123e4567-e89b-12d3-a456-426614174000",
      "property_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d",
      "score": 1350000.0,
      "days_overdue": 30.0,
      "outstanding_amount": 45000.0,
      "monthly_rent": 22500.0,
      "requested_deposit_amount": 45000.0,
      "monthly_income": 60000.0,
      "status": "disbursed",
      "defaulted_at": "2026-11-15T10:00:00Z",
      "created_at": "2026-09-01T08:30:00Z",
      "updated_at": "2026-11-15T10:00:00Z"
    }
  ]
}
```

#### Field & Sorting Notes
- **`score`**: Computed via `days_overdue × outstanding_amount` (`heuristic_v1`). Sorted descending; ties break by oldest unpaid `due_date` first.
- **`days_overdue`**: Days elapsed since the earliest unpaid installment `due_date`; falls back to days since `defaulted_at` (or `updated_at`) if no `repayment_schedules` exist.
- **`outstanding_amount`**: Sum of `pending` + `overdue` installments; falls back to `requested_deposit_amount` if no schedule exists.
- **`count`**: Number of items returned in the current page (`data.length`).
