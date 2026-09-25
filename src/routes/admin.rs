use actix_web::web;

use crate::handlers::admin::{
    assign_role_permission, assign_user_role, create_permission, create_role, create_user,
    delete_permission, delete_role, delete_user, get_permission, get_role, get_user,
    list_audit_events, list_permissions, list_roles, list_sessions, list_users,
    remove_role_permission, remove_user_role, revoke_session, update_permission, update_role,
};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .service(list_audit_events)
            .service(list_users)
            .service(create_user)
            .service(get_user)
            .service(delete_user)
            .service(list_sessions)
            .service(revoke_session)
            .service(assign_user_role)
            .service(remove_user_role)
            .service(list_roles)
            .service(create_role)
            .service(get_role)
            .service(update_role)
            .service(delete_role)
            .service(assign_role_permission)
            .service(remove_role_permission)
            .service(list_permissions)
            .service(create_permission)
            .service(get_permission)
            .service(update_permission)
            .service(delete_permission),
    );
}
