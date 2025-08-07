use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
    http::header::{self, HeaderValue},
    web::Data,
    Error, HttpMessage, HttpRequest,
};
use futures_util::future::{ready, LocalBoxFuture, Ready};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use crate::{
    config::AppConfig,
    models::{auth::Claims, user::User},
    utils::jwt::validate_token,
};

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();

        Box::pin(async move {
            let auth_header = req
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "));

            match auth_header {
                Some(token) => {
                    match validate_token(token) {
                        Ok(claims) => {
                            // Add user claims to request extensions
                            req.extensions_mut().insert(claims);
                            let res = svc.call(req).await?;
                            Ok(res)
                        }
                        Err(_) => Err(ErrorUnauthorized("Invalid or expired token")),
                    }
                }
                None => Err(ErrorUnauthorized("Missing authorization header")),
            }
        })
    }
}

// Helper function to extract user claims from request
pub fn get_user_claims(req: &HttpRequest) -> Option<Claims> {
    req.extensions().get::<Claims>().cloned()
}

// Helper function to check if user has required role
pub fn has_required_role(user_claims: &Claims, required_role: &str) -> bool {
    let role_hierarchy = match user_claims.role.as_str() {
        "admin" => 4,
        "chairman" => 3,
        "secretary" => 2,
        "member" => 1,
        _ => 0,
    };

    let required_hierarchy = match required_role {
        "admin" => 4,
        "chairman" => 3,
        "secretary" => 2,
        "member" => 1,
        _ => 0,
    };

    role_hierarchy >= required_hierarchy
}

// Helper function to check if user can manage another user
pub fn can_manage_user(current_user: &Claims, target_user_role: &str) -> bool {
    let current_hierarchy = match current_user.role.as_str() {
        "admin" => 4,
        "chairman" => 3,
        "secretary" => 2,
        "member" => 1,
        _ => 0,
    };

    let target_hierarchy = match target_user_role {
        "admin" => 4,
        "chairman" => 3,
        "secretary" => 2,
        "member" => 1,
        _ => 0,
    };

    current_hierarchy > target_hierarchy
}
