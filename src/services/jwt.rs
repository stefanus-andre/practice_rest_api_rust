use chrono::{Utc, Duration};
use jsonwebtoken::{encode, decode,  Header, Validation, EncodingKey, DecodingKey, TokenData};
use serde::{ Serialize, Deserialize };

#[derive( Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

fn jwt_secret() -> String {
    std::env::var("JWT_SECRET").expect("JWT_SECRET must be set")
}

fn jwt_exp_seconds() -> i64 {
    let hours: i64 = std::env::var("JWT_EXP_HOURS")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(24 * 7);
    hours * 3600
}

pub fn create_jwt(user_id: &str) -> String {
    let secret = jwt_secret();
    let expiration = Utc::now() + Duration::seconds(jwt_exp_seconds());
    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiration.timestamp() as usize,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes())).unwrap()
}

pub fn decode_jwt(token: &str) -> Result<TokenData<Claims>, jsonwebtoken::errors::Error> {
    let secret = jwt_secret();
    decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &Validation::default())
}