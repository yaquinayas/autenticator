use actix_web::{App, http::StatusCode, test, web};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    db::db::init_pool,
    repository::rbac,
    routes,
    utils::{hash::hash_password, jwt::create_token_pair, jwt::init_keys},
};

#[actix_rt::test]
#[ignore = "requires the configured PostgreSQL test database"]
async fn admin_management_end_to_end() {
    let cfg = AppConfig::from_env();
    init_keys(&cfg).expect("JWT test keys must be available");
    let pool = init_pool(&cfg.database_url)
        .await
        .expect("PostgreSQL test database must be available");
    let suffix = Uuid::new_v4().simple().to_string();
    let admin_id = Uuid::new_v4();
    let admin_email = format!("codex-e2e-admin-{suffix}@example.com");
    let password_hash = hash_password("TemporaryPassword123").unwrap();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3)")
        .bind(admin_id)
        .bind(&admin_email)
        .bind(password_hash)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE name = 'admin'",
    )
    .bind(admin_id)
    .execute(&pool)
    .await
    .unwrap();
    let permissions = rbac::get_permission_for_user(&pool, &admin_id)
        .await
        .unwrap();
    let admin_tokens =
        create_token_pair(&cfg, &admin_id.to_string(), &admin_email, &permissions).unwrap();
    let bearer = format!("Bearer {}", admin_tokens.access_token);
    let refresh_bearer = format!("Bearer {}", admin_tokens.refresh_token);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .app_data(crate::errors::json_config())
            .app_data(crate::errors::query_config())
            .app_data(crate::errors::path_config())
            .configure(routes::init),
    )
    .await;

    let unauthorized = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/admin/users")
            .to_request(),
    )
    .await
    .status();

    let me_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/me")
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let me_status = me_response.status();
    let me: Value = test::read_body_json(me_response).await;
    let me_is_correct = me["user_id"] == admin_id.to_string()
        && me["email"] == admin_email
        && me["perms"]
            .as_array()
            .is_some_and(|items| items.iter().any(|permission| permission == "users.read"));

    let me_with_refresh = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/me")
            .insert_header(("Authorization", refresh_bearer.as_str()))
            .to_request(),
    )
    .await
    .status();

    let invalid_path_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/admin/users/not-a-uuid")
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let invalid_path_status = invalid_path_response.status();
    let invalid_path: Value = test::read_body_json(invalid_path_response).await;

    let invalid_query_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/admin/users?page=abc")
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let invalid_query_status = invalid_query_response.status();
    let invalid_query: Value = test::read_body_json(invalid_query_response).await;

    let invalid_json_response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/admin/users")
            .insert_header(("Authorization", bearer.as_str()))
            .insert_header(("Content-Type", "application/json"))
            .set_payload("{invalid")
            .to_request(),
    )
    .await;
    let invalid_json_status = invalid_json_response.status();
    let invalid_json: Value = test::read_body_json(invalid_json_response).await;

    let target_email = format!("codex-e2e-user-{suffix}@example.com");
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/admin/users")
            .insert_header(("Authorization", bearer.as_str()))
            .set_json(json!({"email": target_email, "password": "TemporaryPassword456"}))
            .to_request(),
    )
    .await;
    let create_user_status = response.status();
    let user: Value = test::read_body_json(response).await;
    let user_id = user["id"].as_str().unwrap();
    let password_was_exposed = user.get("password_hash").is_some();

    let login_response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/login")
            .set_json(json!({"email": target_email, "password": "TemporaryPassword456"}))
            .to_request(),
    )
    .await;
    let login: Value = test::read_body_json(login_response).await;
    let refresh_token = login["refresh_token"].as_str().unwrap().to_string();
    let persisted_refresh: (bool, bool) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM refresh_tokens WHERE user_id = $1 AND token_hash = encode(digest($2, 'sha256'), 'hex')), NOT EXISTS(SELECT 1 FROM refresh_tokens WHERE token_hash = $2)",
    )
    .bind(Uuid::parse_str(user_id).unwrap())
    .bind(&refresh_token)
    .fetch_one(&pool)
    .await
    .unwrap();
    let session_login_response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/login")
            .set_json(json!({"email": target_email, "password": "TemporaryPassword456"}))
            .to_request(),
    )
    .await;
    let session_login: Value = test::read_body_json(session_login_response).await;
    let session_refresh_token = session_login["refresh_token"].as_str().unwrap().to_string();
    let sessions_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/admin/sessions")
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let sessions_status = sessions_response.status();
    let sessions: Value = test::read_body_json(sessions_response).await;
    let target_session_id = sessions
        .as_array()
        .unwrap()
        .iter()
        .find(|session| session["user_id"] == user_id)
        .and_then(|session| session["id"].as_str())
        .unwrap();
    let revoke_session_status = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/auth/api/admin/sessions/{target_session_id}"))
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let revoked_session_refresh_status = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/refresh")
            .set_json(json!({"refresh_token": session_refresh_token}))
            .to_request(),
    )
    .await
    .status();

    let role_name = format!("e2e_role_{suffix}");
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/admin/roles")
            .insert_header(("Authorization", bearer.as_str()))
            .set_json(json!({"name": role_name}))
            .to_request(),
    )
    .await;
    let create_role_status = response.status();
    let role: Value = test::read_body_json(response).await;
    let role_id = role["id"].as_str().unwrap();

    let permission_name = format!("e2e_{suffix}.read");
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/admin/permissions")
            .insert_header(("Authorization", bearer.as_str()))
            .set_json(json!({"name": permission_name}))
            .to_request(),
    )
    .await;
    let create_permission_status = response.status();
    let permission: Value = test::read_body_json(response).await;
    let permission_id = permission["id"].as_str().unwrap();

    let user_role_uri = format!("/auth/api/admin/users/{user_id}/roles/{role_id}");
    let assign_user_role_first = test::call_service(
        &app,
        test::TestRequest::put()
            .uri(&user_role_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let assign_user_role_second = test::call_service(
        &app,
        test::TestRequest::put()
            .uri(&user_role_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();

    let role_permission_uri =
        format!("/auth/api/admin/roles/{role_id}/permissions/{permission_id}");
    let assign_role_permission_first = test::call_service(
        &app,
        test::TestRequest::put()
            .uri(&role_permission_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let assign_role_permission_second = test::call_service(
        &app,
        test::TestRequest::put()
            .uri(&role_permission_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();

    let detail_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/auth/api/admin/users/{user_id}"))
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let detail_status = detail_response.status();
    let detail: Value = test::read_body_json(detail_response).await;
    let detail_has_role = detail["roles"]
        .as_array()
        .unwrap()
        .iter()
        .any(|role| role["name"] == role_name);
    let detail_has_permission = detail["effective_permissions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|permission| permission["name"] == permission_name);

    let refresh_response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/refresh")
            .set_json(json!({"refresh_token": refresh_token}))
            .to_request(),
    )
    .await;
    let refresh_status = refresh_response.status();
    let refreshed: Value = test::read_body_json(refresh_response).await;
    let refreshed_access = refreshed["access_token"].as_str().unwrap();
    let rotated_refresh_token = refreshed["refresh_token"].as_str().unwrap().to_string();
    let refreshed_claims = crate::utils::jwt::verify_jwt_rs256(refreshed_access).unwrap();
    let refresh_has_permission = refreshed_claims
        .claims
        .perms
        .iter()
        .any(|permission| permission == &permission_name);
    let old_refresh_status = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/refresh")
            .set_json(json!({"refresh_token": refresh_token}))
            .to_request(),
    )
    .await
    .status();
    let logout_status = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/logout")
            .set_json(json!({"refresh_token": rotated_refresh_token}))
            .to_request(),
    )
    .await
    .status();
    let logged_out_refresh_status = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/api/refresh")
            .set_json(json!({"refresh_token": rotated_refresh_token}))
            .to_request(),
    )
    .await
    .status();
    let audit_response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/auth/api/admin/audit-events")
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await;
    let audit_status = audit_response.status();
    let audit_events: Value = test::read_body_json(audit_response).await;
    let audited_actions: Vec<&str> = audit_events
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["user_id"] == user_id)
        .filter_map(|event| event["action"].as_str())
        .collect();

    let conflict = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/auth/api/admin/roles/{role_id}"))
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();

    let remove_role_permission_first = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&role_permission_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let remove_role_permission_second = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&role_permission_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let remove_user_role_first = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&user_role_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();
    let remove_user_role_second = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&user_role_uri)
            .insert_header(("Authorization", bearer.as_str()))
            .to_request(),
    )
    .await
    .status();

    sqlx::query("DELETE FROM users WHERE id = $1 OR id = $2")
        .bind(admin_id)
        .bind(Uuid::parse_str(user_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(Uuid::parse_str(role_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM permissions WHERE id = $1")
        .bind(Uuid::parse_str(permission_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(unauthorized, StatusCode::UNAUTHORIZED);
    assert_eq!(me_status, StatusCode::OK);
    assert!(me_is_correct);
    assert_eq!(me_with_refresh, StatusCode::UNAUTHORIZED);
    assert_eq!(invalid_path_status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid_path["code"], "invalid_path");
    assert_eq!(invalid_query_status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid_query["code"], "invalid_query");
    assert_eq!(invalid_json_status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid_json["code"], "invalid_json");
    assert_eq!(create_user_status, StatusCode::CREATED);
    assert_eq!(create_role_status, StatusCode::CREATED);
    assert_eq!(create_permission_status, StatusCode::CREATED);
    assert!(!password_was_exposed);
    assert!(persisted_refresh.0);
    assert!(persisted_refresh.1);
    assert_eq!(sessions_status, StatusCode::OK);
    assert_eq!(revoke_session_status, StatusCode::NO_CONTENT);
    assert_eq!(revoked_session_refresh_status, StatusCode::UNAUTHORIZED);
    assert_eq!(assign_user_role_first, StatusCode::NO_CONTENT);
    assert_eq!(assign_user_role_second, StatusCode::NO_CONTENT);
    assert_eq!(assign_role_permission_first, StatusCode::NO_CONTENT);
    assert_eq!(assign_role_permission_second, StatusCode::NO_CONTENT);
    assert_eq!(detail_status, StatusCode::OK);
    assert!(detail_has_role);
    assert!(detail_has_permission);
    assert_eq!(refresh_status, StatusCode::OK);
    assert!(refresh_has_permission);
    assert_eq!(old_refresh_status, StatusCode::UNAUTHORIZED);
    assert_eq!(logout_status, StatusCode::NO_CONTENT);
    assert_eq!(logged_out_refresh_status, StatusCode::UNAUTHORIZED);
    assert_eq!(audit_status, StatusCode::OK);
    assert!(audited_actions.contains(&"login"));
    assert!(audited_actions.contains(&"refresh"));
    assert!(audited_actions.contains(&"logout"));
    assert_eq!(conflict, StatusCode::CONFLICT);
    assert_eq!(remove_role_permission_first, StatusCode::NO_CONTENT);
    assert_eq!(remove_role_permission_second, StatusCode::NO_CONTENT);
    assert_eq!(remove_user_role_first, StatusCode::NO_CONTENT);
    assert_eq!(remove_user_role_second, StatusCode::NO_CONTENT);
}
