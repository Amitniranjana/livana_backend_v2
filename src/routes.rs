use crate::app_state::AppState;
use crate::handlers::listing::{
    create_property, delete_property, get_broker_properties, get_properties, get_property_by_id,
    get_saved_properties, like_property, report_property, save_property, search_properties,
    unlike_property, unsave_property, update_property,
};
use axum::{
    Router,
    routing::{delete, get, post, put},
};

pub fn health_routes() -> Router<AppState> {
    Router::new().route("/health", get(crate::handlers::health::get_health))
}

pub fn auth_routes(state: AppState) -> Router<AppState> {
    use crate::handlers::auth::{
        change_password, resend_otp, reset_password, send_forgot_password_link, send_otp, signin,
        signout, signup, update_associate_type, verify_otp,
    };
    use axum::{routing::patch, middleware};
    
    let signin_route = Router::new()
        .route("/api/auth/signin", post(signin))
        .layer(middleware::from_fn_with_state(state.clone(), crate::utils::rate_limit::login_rate_limiter));

    Router::new()
        .route("/api/auth/signup", post(signup))
        .merge(signin_route)
        .route("/api/auth/signout", post(signout))
        .route("/api/auth/send-otp", post(send_otp))
        .route("/api/auth/verify-otp", post(verify_otp))
        .route("/api/auth/resend-otp", post(resend_otp))
        .route("/api/auth/associate-type", patch(update_associate_type))
        .route(
            "/api/auth/send-forgot-password-link",
            post(send_forgot_password_link),
        )
        .route("/api/auth/reset-password", post(reset_password))
        .route("/api/auth/change-password", post(change_password))
        .route(
            "/auth/google",
            post(crate::handlers::google_auth::google_signin),
        )
}

pub fn admin_auth_routes() -> Router<AppState> {
    use crate::handlers::admin_auth::{admin_login, admin_logout, admin_me};
    use axum::routing::{get, post};
    Router::new()
        .route("/api/admin/auth/login", post(admin_login))
        .route("/api/admin/auth/logout", post(admin_logout))
        .route("/api/admin/auth/me", get(admin_me))
}

pub fn user_routes() -> Router<AppState> {
    use crate::handlers::user::{get_profile, update_profile, upload_profile_image};
    Router::new()
        .route("/api/user/profile", get(get_profile))
        .route("/api/user/profile", put(update_profile))
        .route("/api/user/profile/upload-image", post(upload_profile_image))
}

pub fn listing_routes() -> Router<AppState> {
    Router::new()
        // Collection
        .route("/api/properties", get(get_properties))
        .route("/api/properties", post(create_property))
        // Broker's and Builder's own listings
        .route("/api/properties/broker", get(get_broker_properties))
        .route("/api/properties/builder", get(get_broker_properties))
        // Search
        .route("/api/properties/search", get(search_properties))
        // Saved properties list
        .route("/api/properties/saved", get(get_saved_properties))
        // Single property CRUD
        .route("/api/properties/{id}", get(get_property_by_id))
        .route("/api/properties/{id}", put(update_property))
        .route("/api/properties/{id}", delete(delete_property))
        // Like / Unlike
        .route("/api/properties/{id}/like", post(like_property))
        .route("/api/properties/{id}/like", delete(unlike_property))
        // Save / Unsave
        .route("/api/properties/{id}/save", post(save_property))
        .route("/api/properties/{id}/save", delete(unsave_property))
        // Report
        .route("/api/properties/{id}/report", post(report_property))
        // Listing Images Upload (New API)
        .route(
            "/api/listings/upload/images",
            post(crate::handlers::listing_image::upload_listing_images)
                .layer(axum::extract::DefaultBodyLimit::disable()),
        )
}

pub fn broker_routes() -> Router<AppState> {
    use crate::handlers::broker::{get_profile, onboarding};
    Router::new()
        .route("/api/broker/onboarding", post(onboarding))
        .route("/api/broker/profile", get(get_profile))
}

pub fn builder_projects_routes() -> Router<AppState> {
    use crate::handlers::project::{
        attach_unit_to_project, create_project, delete_project, enquire_project,
        get_builder_projects, get_project_by_id, get_project_enquiries, search_projects,
        update_project,
    };
    Router::new()
        .route("/api/builder/projects", post(create_project).get(get_builder_projects))
        .route("/api/builder/projects/{id}", put(update_project).delete(delete_project))
        .route("/api/builder/projects/{id}/units", post(attach_unit_to_project))
        .route("/api/builder/projects/{id}/enquiries", get(get_project_enquiries))
        .route("/api/projects", get(search_projects))
        .route("/api/projects/{id}", get(get_project_by_id))
        .route("/api/projects/{id}/enquire", post(enquire_project))
}

pub fn builder_visits_routes() -> Router<AppState> {
    use crate::handlers::builder_visits::get_builder_visits;
    Router::new().route("/api/builder/visits", get(get_builder_visits))
}

pub fn builder_routes() -> Router<AppState> {
    use crate::handlers::builder::{get_profile, onboarding, update_profile};
    Router::new()
        .route("/api/builder/onboarding", post(onboarding))
        .route("/api/builder/profile", get(get_profile).put(update_profile))
}

pub fn associate_routes() -> Router<AppState> {
    use crate::handlers::associate::{
        get_associate_profile, get_associate_types, register_associate, upload_kyc_documents,
    };
    Router::new()
        .route("/api/v1/associates/register", post(register_associate))
        .route("/api/v1/associates/{id}/kyc", post(upload_kyc_documents))
        .route("/api/v1/associates/me", get(get_associate_profile))
        .route("/api/v1/associate-types", get(get_associate_types))
}

pub fn career_routes() -> Router<AppState> {
    use crate::handlers::career::{get_career_detail, list_careers};
    Router::new()
        .route("/api/careers", get(list_careers))
        .route("/api/careers/jobs", get(list_careers)) // ALIAS
        .route("/api/careers/{job_id}", get(get_career_detail))
        .route("/api/careers/jobs/{job_id}", get(get_career_detail)) // ALIAS
}

pub fn careers_routes() -> Router<AppState> {
    use crate::handlers::careers::{
        apply_job, edit_job, get_applicants, get_job_detail, list_jobs, post_job,
        my_posted_jobs, update_application_status,
    };
    use axum::routing::patch;
    Router::new()
        .route("/api/v1/jobs", post(post_job).get(list_jobs))
        .route("/api/v1/jobs/mine", get(my_posted_jobs))
        .route("/api/v1/jobs/{job_id}", get(get_job_detail).put(edit_job))
        .route("/api/v1/jobs/{job_id}/apply", post(apply_job))
        .route("/api/v1/jobs/{job_id}/applicants", get(get_applicants))
        .route("/api/v1/jobs/{job_id}/applications/{application_id}/status", patch(update_application_status))
}

pub fn reviews_routes() -> Router<AppState> {
    use crate::handlers::reviews::{add_review, get_reviews};
    Router::new()
        .route("/api/v1/reviews", post(add_review))
        .route("/api/v1/associates/{id}/reviews", get(get_reviews))
}

/// Property Search + Filters (Steps 1 & 2)
pub fn property_search_routes() -> Router<AppState> {
    use crate::handlers::property_search::{get_filters_handler, search_properties_handler};
    Router::new()
        .route("/api/v1/properties/search", get(search_properties_handler))
        .route("/api/v1/properties/filters", get(get_filters_handler))
}

/// Autocomplete / Suggestions (Step 3)
pub fn suggestions_routes() -> Router<AppState> {
    use crate::handlers::property_search::get_suggestions_handler;
    Router::new().route("/api/v1/search/suggestions", get(get_suggestions_handler))
}

/// CareCrew Module (Step 4)
pub mod carecrew;
pub use carecrew::{bookings_routes, carecrew_routes};

/// CareCrew Tickets (Support Module)
pub fn carecrew_ticket_routes() -> Router<AppState> {
    use crate::handlers::carecrew_tickets::{
        add_comment_handler, create_ticket_handler, get_ticket_handler, list_tickets_handler,
        update_ticket_handler,
    };
    use axum::routing::patch;
    Router::new()
        .route("/api/v1/carecrew/tickets", post(create_ticket_handler))
        .route("/api/v1/carecrew/tickets", get(list_tickets_handler))
        .route(
            "/api/v1/carecrew/tickets/{ticketId}",
            get(get_ticket_handler),
        )
        .route(
            "/api/v1/carecrew/tickets/{ticketId}",
            patch(update_ticket_handler),
        )
        .route(
            "/api/v1/carecrew/tickets/{ticketId}/comments",
            post(add_comment_handler),
        )
}

/// Recent Chats (JWT-protected)
pub fn recent_chats_routes() -> Router<AppState> {
    use crate::handlers::recent_chats::get_recent_chats;
    Router::new().route("/api/v1/chats/recent", get(get_recent_chats))
}

/// Saved Properties (JWT-protected)
pub fn saved_properties_routes() -> Router<AppState> {
    use crate::handlers::saved_properties::{get_saved_properties, save_property, unsave_property};
    use axum::routing::delete;
    Router::new()
        .route("/api/v1/properties/{id}/save", post(save_property))
        .route("/api/v1/properties/{id}/save", delete(unsave_property))
        .route(
            "/api/v1/users/me/saved-properties",
            get(get_saved_properties),
        )
}

/// Notifications (JWT-protected)
pub fn notifications_routes() -> Router<AppState> {
    use crate::handlers::notifications::{get_notifications, mark_notification_read};
    use axum::routing::patch;
    Router::new()
        .route("/api/v1/notifications", get(get_notifications))
        .route(
            "/api/v1/notifications/{id}/read",
            patch(mark_notification_read),
        )
}

/// Property Filter (JWT-protected)
pub fn property_filter_routes() -> Router<AppState> {
    use crate::handlers::property_filter::filter_properties;
    Router::new().route("/api/v1/properties", get(filter_properties))
}

/// Referrals APIs (JWT-protected)
pub fn referrals_routes() -> Router<AppState> {
    use crate::handlers::referrals::{get_referrals_me, get_referrals_rewards, get_referrals_history};

    Router::new()
        .route("/api/v1/referrals/me", get(get_referrals_me))
        .route("/api/v1/referrals/rewards", get(get_referrals_rewards))
        .route("/api/v1/referrals/history", get(get_referrals_history))
}

/// Community APIs (JWT-protected)
pub mod community;
pub use community::community_routes;

/// Moderation APIs (JWT-protected)
pub fn moderation_routes() -> Router<AppState> {
    use crate::handlers::moderation::{
        archive_chat, block_user, report_entity, unarchive_chat, unblock_user,
    };
    Router::new()
        .route(
            "/api/v1/users/{id}/block",
            post(block_user).delete(unblock_user),
        )
        .route("/api/v1/users/{id}/unblock", post(unblock_user))
        .route("/api/v1/report", post(report_entity))
        .route(
            "/api/v1/chats/{id}/archive",
            post(archive_chat).delete(unarchive_chat),
        )
        .route("/api/v1/chats/{id}/unarchive", post(unarchive_chat))
}

/// Vibe APIs (JWT-protected)
pub fn vibes_routes() -> Router<AppState> {
    use crate::handlers::vibes::{accept_vibe, get_matches, reject_vibe, send_vibe};
    Router::new()
        .route("/api/v1/vibes", post(send_vibe))
        .route("/api/v1/vibes/matches", get(get_matches))
        .route("/api/v1/vibes/{id}/accept", post(accept_vibe))
        .route("/api/v1/vibes/{id}/reject", post(reject_vibe))
}

/// Language APIs (JWT-protected)
pub fn language_routes() -> Router<AppState> {
    use crate::handlers::language::{get_languages, set_preferred_language};
    use axum::routing::patch;
    Router::new()
        .route("/api/v1/languages", get(get_languages))
        .route("/api/v1/users/me/language", patch(set_preferred_language))
}

/// Expo Event APIs (JWT-protected)
pub mod expo;
pub use expo::expo_routes;

/// Service Provider Listing APIs
pub mod service_listing;
pub use service_listing::service_listing_routes;

/// CareCrew Review APIs
pub fn carecrew_review_routes() -> Router<AppState> {
    use crate::handlers::carecrew_reviews::{
        create_review, delete_review, edit_review, get_provider_reviews, reply_to_review,
    };
    Router::new()
        .route("/api/reviews/carecrew", post(create_review))
        .route(
            "/api/reviews/carecrew/{id}",
            get(get_provider_reviews)
                .put(edit_review)
                .delete(delete_review),
        )
        .route("/api/reviews/carecrew/{id}/reply", post(reply_to_review))
}

/// Property Review APIs
pub fn property_review_routes() -> Router<AppState> {
    use crate::handlers::property_reviews::{
        create_review, delete_review, edit_review, get_property_reviews, reply_to_review,
    };
    Router::new()
        .route("/api/reviews/property", post(create_review))
        .route(
            "/api/reviews/property/{id}",
            get(get_property_reviews)
                .put(edit_review)
                .delete(delete_review),
        )
        .route("/api/reviews/property/{id}/reply", post(reply_to_review))
}

/// Analytics APIs (public)
pub fn analytics_routes() -> Router<AppState> {
    use crate::handlers::analytics::{get_rent_comparison, get_rent_heatmap, get_rent_trends};
    Router::new()
        .route("/api/v1/analytics/rent-trends", get(get_rent_trends))
        .route("/api/v1/analytics/rent-heatmap", get(get_rent_heatmap))
        .route(
            "/api/v1/analytics/rent-comparison",
            get(get_rent_comparison),
        )
}

pub mod chat_routes;
pub use chat_routes::chat_routes;

pub mod kyc;
pub use kyc::kyc_routes;

pub mod chat;
pub mod visit;

pub mod unified_listing;
pub use unified_listing::unified_listing_routes;

/// Property Share (public, no auth)
pub fn share_routes() -> Router<AppState> {
    Router::new()
        .route("/share/property/{id}", get(crate::handlers::share::share_property))
        .route("/share/news/{id}", get(crate::handlers::share::share_news))
        .route("/share/expo/{id}", get(crate::handlers::share::share_expo))
        .route("/share/carecrew/{id}", get(crate::handlers::share::share_carecrew))
}

pub fn news_routes() -> Router<AppState> {
    use crate::handlers::news::{
        admin_action_news, create_news, get_news, track_news_action, update_news,
        user_create_news, like_news, unlike_news, save_news, unsave_news, report_news, add_comment, get_comments
    };
    use axum::routing::patch;
    Router::new()
        // Public endpoints
        .route("/api/v1/news", get(get_news))
        .route("/api/v1/news", post(user_create_news))
        .route("/api/v1/news/{id}/action", post(track_news_action))
        // Interactions
        .route("/api/v1/news/{id}/like", post(like_news).delete(unlike_news))
        .route("/api/v1/news/{id}/save", post(save_news).delete(unsave_news))
        .route("/api/v1/news/{id}/report", post(report_news))
        .route("/api/v1/news/{id}/comments", post(add_comment).get(get_comments))
        // Image Upload
        .route("/api/v1/news/upload/images", post(crate::handlers::listing_image::upload_listing_images).layer(axum::extract::DefaultBodyLimit::disable()))
        // Admin endpoints (in real app should have admin auth layer)
        .route("/api/v1/admin/news", post(create_news))
        .route("/api/v1/admin/news/{id}", put(update_news))
        .route("/api/v1/admin/news/{id}/action", patch(admin_action_news))
}

pub fn admin_stats_routes(state: AppState) -> Router<AppState> {
    use crate::handlers::admin_stats::{get_stats, get_stats_location, get_stats_trend};
    use axum::routing::get;
    
    let schema_route = Router::new()
        .route("/api/admin/schema", get(crate::handlers::admin_schema::get_admin_schema))
        .route_layer(axum::middleware::from_fn_with_state(state, crate::utils::admin_auth_guard::admin_auth_guard));

    Router::new()
        .route("/api/admin/stats", get(get_stats))
        .route("/api/admin/stats/trend", get(get_stats_trend))
        .route("/api/admin/stats/location", get(get_stats_location))
        .merge(schema_route)
}

pub fn admin_analytics_routes() -> Router<AppState> {
    use crate::handlers::admin_analytics::{get_engagement, get_kyc_funnel, get_rent_trends};
    use axum::routing::get;
    Router::new()
        .route("/api/admin/analytics/rent-trends", get(get_rent_trends))
        .route("/api/admin/analytics/engagement", get(get_engagement))
        .route("/api/admin/analytics/kyc", get(get_kyc_funnel))
}

pub mod admin_users;
pub use admin_users::admin_users_routes;

pub mod admin_kyc;
pub use admin_kyc::admin_kyc_routes;

pub mod admin_files;
pub use admin_files::admin_files_routes;

pub mod admin_properties;
pub use admin_properties::admin_properties_routes;

pub fn builder_analytics_routes() -> Router<AppState> {
    use crate::handlers::builder_analytics::{
        get_dashboard_overview, get_visits_trend, get_project_performance, get_top_properties,
        get_leads_trend, get_views_trend, get_leads, update_lead_status
    };
    use axum::routing::{get, patch};
    Router::new()
        .route("/api/builder/dashboard/overview", get(get_dashboard_overview))
        .route("/api/builder/dashboard/visits-trend", get(get_visits_trend))
        .route("/api/builder/dashboard/leads-trend", get(get_leads_trend))
        .route("/api/builder/dashboard/views-trend", get(get_views_trend))
        .route("/api/builder/dashboard/project-performance", get(get_project_performance))
        .route("/api/builder/dashboard/top-properties", get(get_top_properties))
        .route("/api/builder/dashboard/leads", get(get_leads))
        .route("/api/builder/dashboard/leads/{id}/status", patch(update_lead_status))
}

pub mod admin_chat;
pub use admin_chat::admin_chat_routes;

pub mod admin_reports;
pub use admin_reports::admin_reports_routes;

pub mod admin_logs;
pub use admin_logs::admin_logs_routes;

pub mod admin_user_chats;
pub use admin_user_chats::admin_user_chats_routes;

pub fn builder_crm_routes() -> Router<AppState> {
    use crate::handlers::builder_crm::{
        create_crm_lead, delete_crm_lead, get_crm_leads, update_crm_lead, update_crm_lead_status,
    };
    use axum::routing::{get, patch, put};
    Router::new()
        .route("/api/builder/crm-leads", get(get_crm_leads).post(create_crm_lead))
        .route("/api/builder/crm-leads/{id}", put(update_crm_lead).delete(delete_crm_lead))
        .route("/api/builder/crm-leads/{id}/status", patch(update_crm_lead_status))
}

pub fn ping_routes() -> Router<AppState> {
    use crate::handlers::pings::{
        close_ping, create_ping, delete_ping, get_matching_pings, get_my_pings,
        get_ping_detail, get_ping_responses, respond_to_ping,
    };
    use axum::routing::{get, patch, post};
    
    Router::new()
        .route("/api/v1/pings", post(create_ping))
        .route("/api/v1/pings/mine", get(get_my_pings))
        .route("/api/v1/pings/matching", get(get_matching_pings))
        .route("/api/v1/pings/{pingId}", get(get_ping_detail).delete(delete_ping))
        .route("/api/v1/pings/{pingId}/close", patch(close_ping))
        .route("/api/v1/pings/{pingId}/respond", post(respond_to_ping))
        .route("/api/v1/pings/{pingId}/responses", get(get_ping_responses))
}

pub mod zero_deposit;
pub mod loan_risk;
pub use loan_risk::loan_risk_routes;

// ── Issue 100: Collections prioritization ─────────────────────────────────────
pub fn collections_routes(state: AppState) -> Router<AppState> {
    use crate::handlers::collections::get_prioritized_defaults_handler;
    use axum::routing::get;

    Router::new()
        .route(
            "/api/admin/loans/defaults/prioritized",
            get(get_prioritized_defaults_handler),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            crate::utils::admin_auth_guard::admin_auth_guard,
        ))
}

// ── Issue 99: Nudge experiment admin endpoints ────────────────────────────────
pub fn nudge_routes(state: AppState) -> Router<AppState> {
    use crate::handlers::nudge_experiments::{
        create_experiment, get_experiment_results, list_experiments, preview_tenant_strategy,
        send_nudge_reminder, update_experiment, update_nudge_outcome,
    };
    use axum::routing::{get, patch, post};

    Router::new()
        .route(
            "/api/admin/notifications/experiments",
            post(create_experiment).get(list_experiments),
        )
        .route(
            "/api/admin/notifications/experiments/{id}",
            patch(update_experiment),
        )
        .route(
            "/api/admin/notifications/experiments/{id}/results",
            get(get_experiment_results),
        )
        .route(
            "/api/admin/notifications/nudge/strategy/{tenant_id}",
            get(preview_tenant_strategy),
        )
        // System endpoint: send a nudge reminder for a tenant (called by scheduler)
        .route(
            "/api/admin/notifications/nudge",
            post(send_nudge_reminder),
        )
        .route(
            "/api/admin/notifications/nudge/{log_id}/outcome",
            patch(update_nudge_outcome),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            crate::utils::admin_auth_guard::admin_auth_guard,
        ))
}

pub fn zero_deposit_routes(state: AppState) -> Router<AppState> {
    Router::new().nest("/api/v1/zero-deposit", zero_deposit::router(state))
}

pub fn zd_internal_routes() -> Router<AppState> {
    crate::handlers::zd_internal_callbacks::internal_routes()
}



pub fn admin_zero_deposit_routes(state: AppState) -> Router<AppState> {
    use crate::handlers::admin_zero_deposit::{
        admin_add_document_request, admin_get_redemption_messages, admin_review_document,
        admin_send_redemption_message, approve_redemption, approve_zero_deposit, forfeit_default,
        get_admin_redemption_detail, get_admin_redemptions, get_ai_config, get_assessment,
        get_dashboard_counters, get_defaulted_zero_deposits, get_monthly_reports,
        get_token_transactions, get_zero_deposit_detail, get_zero_deposit_ledger,
        get_zero_deposits, manual_issue_tokens, override_assessment, patch_ai_config,
        recover_default, reject_redemption, reject_zero_deposit, release_redemption,
        rerun_assessment, revoke_tokens, suspend_default, update_user_tier,
    };
    use axum::routing::{get, patch, post};

    Router::new()
        // Redemptions endpoints (must precede /{id} so static segment /redemptions matches cleanly)
        .route("/api/admin/zero-deposit/redemptions", get(get_admin_redemptions))
        .route("/api/admin/zero-deposit/redemptions/{id}", get(get_admin_redemption_detail))
        .route("/api/admin/zero-deposit/redemptions/{id}/messages", get(admin_get_redemption_messages).post(admin_send_redemption_message))
        .route("/api/admin/zero-deposit/redemptions/{id}/document-requests", post(admin_add_document_request))
        .route("/api/admin/zero-deposit/redemptions/{id}/documents/{document_id}", patch(admin_review_document))
        .route("/api/admin/zero-deposit/redemptions/{id}/approve", patch(approve_redemption))
        .route("/api/admin/zero-deposit/redemptions/{id}/mark-released", patch(release_redemption))
        .route("/api/admin/zero-deposit/redemptions/{id}/release", patch(release_redemption))
        .route("/api/admin/zero-deposit/redemptions/{id}/reject", patch(reject_redemption))

        // Static configuration, dashboard, tokens, and report endpoints (must precede /{id})
        .route("/api/admin/zero-deposit/defaults", get(get_defaulted_zero_deposits))
        .route("/api/admin/zero-deposit/ai-config", get(get_ai_config).patch(patch_ai_config))
        .route("/api/admin/zero-deposit/dashboard-counters", get(get_dashboard_counters))
        .route("/api/admin/zero-deposit/tokens/{allocation_id}/revoke", patch(revoke_tokens))
        .route("/api/admin/zero-deposit/tokens/{allocation_id}/transactions", get(get_token_transactions))
        .route("/api/admin/zero-deposit/users/{user_id}/tier", patch(update_user_tier))
        .route("/api/admin/zero-deposit/reports/monthly", get(get_monthly_reports))

        // Zero Deposit application lifecycle endpoints
        .route("/api/admin/zero-deposit", get(get_zero_deposits))
        .route("/api/admin/zero-deposit/{id}", get(get_zero_deposit_detail))
        .route("/api/admin/zero-deposit/{id}/approve", patch(approve_zero_deposit))
        .route("/api/admin/zero-deposit/{id}/reject", patch(reject_zero_deposit))
        .route("/api/admin/zero-deposit/{id}/assessment", get(get_assessment))
        .route("/api/admin/zero-deposit/{id}/assessment/rerun", post(rerun_assessment))
        .route("/api/admin/zero-deposit/{id}/assessment/override", patch(override_assessment))
        .route("/api/admin/zero-deposit/{id}/tokens/issue", post(manual_issue_tokens))
        .route("/api/admin/zero-deposit/{id}/ledger", get(get_zero_deposit_ledger))
        .route("/api/admin/zero-deposit/{id}/default/suspend", patch(suspend_default))
        .route("/api/admin/zero-deposit/{id}/default/forfeit", patch(forfeit_default))
        .route("/api/admin/zero-deposit/{id}/default/recover", patch(recover_default))

        // Pending actions admin endpoints
        .route("/api/admin/zero-deposit/{id}/employer-verification", patch(crate::handlers::zd_actions_handler::admin_verify_employer))
        .route("/api/admin/zero-deposit/{id}/co-applicants", get(crate::handlers::zd_actions_handler::admin_get_co_applicants))
        .route("/api/admin/zero-deposit/{id}/landlord-reference/{reference_id}", patch(crate::handlers::zd_actions_handler::admin_verify_landlord_reference))
        // Apply admin auth guard
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            crate::utils::admin_auth_guard::admin_auth_guard,
        ))
}
