use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[auth(username)]
    pub username: String,
    pub name: String,
    pub email: String,
    pub real_name: Option<String>,
    pub memo: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub legacy_password: Option<String>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_admin: bool,
    #[default]
    pub read_force: i32,
    #[default]
    pub accepted: i32,
    #[default]
    pub submitted: i32,
    #[default]
    pub grade: i32,
    #[default]
    pub group_id: i32,
    pub last_ip: Option<String>,
    pub password_tip: Option<String>,
    #[serde(skip)]
    pub password_tip_answer: Option<String>,
    pub user_style: Option<String>,
    pub wallpaper: Option<String>,
    pub registered_at: Option<i32>,
    #[default]
    pub navbar_dark: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn public_name(&self) -> &str {
        if self.name.is_empty() {
            &self.username
        } else {
            &self.name
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().email(),
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }
}
