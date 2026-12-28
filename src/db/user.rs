use crate::{
    config::AppConfig,
    db::{
        actions::Actions,
        entities::{
            personhist,
            prelude::{Personhist, Rvperson, TempPassword},
            rvperson, saldohistory, temppassword,
        },
    },
    error::{AppError, Result},
};
use anyhow::anyhow;
use bcrypt;
use chrono::{DateTime, Duration, Utc};
use rand::RngExt;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait,
    FromQueryResult, QueryFilter, QueryOrder, QuerySelect, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Serialize, Eq, PartialEq, Clone)]
pub enum Role {
    Admin,
    User,
    Inactive,
}

impl Role {
    pub fn is_valid(role: &str) -> bool {
        matches!(
            role.to_ascii_lowercase().as_str(),
            "admin" | "user" | "inactive"
        )
    }
}

impl From<i32> for Role {
    fn from(id: i32) -> Self {
        match id {
            1 => Role::Admin,
            7 => Role::Inactive,
            _ => Role::User,
        }
    }
}

impl From<String> for Role {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "admin" => Role::Admin,
            "inactive" => Role::Inactive,
            _ => Role::User,
        }
    }
}

impl From<Role> for i32 {
    fn from(role: Role) -> Self {
        match role {
            Role::Admin => 1,
            Role::User => 2,
            Role::Inactive => 7,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PrivacyLevel {
    NoLimits,
    HideUsername,
    HideAll,
}

impl From<PrivacyLevel> for i32 {
    fn from(value: PrivacyLevel) -> Self {
        match value {
            PrivacyLevel::NoLimits => 0,
            PrivacyLevel::HideUsername => 1,
            PrivacyLevel::HideAll => 2,
        }
    }
}

impl From<i32> for PrivacyLevel {
    fn from(privacy_level: i32) -> Self {
        match privacy_level {
            0 => PrivacyLevel::NoLimits,
            1 => PrivacyLevel::HideUsername,
            2 => PrivacyLevel::HideAll,
            _ => PrivacyLevel::NoLimits,
        }
    }
}

#[derive(Clone)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub full_name: String,
    pub email: String,
    pub role: Role,
    pub saldo: i32,
    pub privacy_level: PrivacyLevel,
    pub password_hash: String,
    pub temp_password_hash: Option<String>,
    pub rfid_hash: Option<String>,
}

impl From<(rvperson::Model, Option<temppassword::Model>)> for User {
    fn from((user, temp_password): (rvperson::Model, Option<temppassword::Model>)) -> Self {
        Self {
            id: user.userid,
            username: user.name,
            full_name: user.realname.unwrap_or("No name".to_string()),
            email: user.univident,
            role: user.roleid.into(),
            saldo: user.saldo,
            privacy_level: user.privacy_level.into(),
            password_hash: user.pass,
            rfid_hash: user.rfid,
            temp_password_hash: temp_password.map(|m| m.temp_password),
        }
    }
}

impl From<rvperson::Model> for User {
    fn from(user: rvperson::Model) -> Self {
        Self {
            id: user.userid,
            username: user.name,
            full_name: user.realname.unwrap_or("No name".to_string()),
            email: user.univident,
            role: user.roleid.into(),
            saldo: user.saldo,
            privacy_level: user.privacy_level.into(),
            password_hash: user.pass,
            rfid_hash: user.rfid,
            temp_password_hash: None,
        }
    }
}

pub struct UpdateUserData {
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub role: Option<Role>,
    pub saldo: Option<i32>,
    pub privacy_level: Option<PrivacyLevel>,
    pub password: Option<String>,
    pub rfid: Option<String>,
}

#[derive(Serialize, Deserialize, FromQueryResult)]
pub struct Leaderboard {
    username: String,
    saldo: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertUserData {
    pub username: String,
    pub password: String,
    pub full_name: String,
    pub email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deposit {
    pub deposit_id: i32,
    pub time: DateTime<Utc>,
    pub amount: i32,
    pub balance_after: i32,
}

pub async fn get_all_users(db: &DatabaseConnection) -> Result<Vec<User>> {
    let cutoff = Utc::now() - Duration::minutes(15);

    let result = Rvperson::find()
        .find_also_related(TempPassword)
        .filter(
            Condition::any()
                .add(temppassword::Column::CreatedAt.gte(cutoff))
                .add(temppassword::Column::Userid.is_null()),
        )
        .all(db)
        .await?;

    let users = result.iter().map(|u| User::from(u.to_owned())).collect();

    Ok(users)
}

pub async fn find_user_by_id(user_id: i32, db: &DatabaseConnection) -> Result<User> {
    let cutoff = Utc::now() - Duration::minutes(15);

    let result = Rvperson::find_by_id(user_id)
        .find_also_related(TempPassword)
        .filter(
            Condition::any()
                .add(temppassword::Column::CreatedAt.gte(cutoff))
                .add(temppassword::Column::Userid.is_null()),
        )
        .one(db)
        .await?
        .ok_or_else(|| {
            tracing::error!("Cannot find user by id {user_id} from database");
            AppError::NotFound("User does not exist".to_string())
        })?;

    Ok(result.into())
}

pub async fn find_user_by_username(username: &str, db: &DatabaseConnection) -> Result<User> {
    let cutoff = Utc::now() - Duration::minutes(15);

    let result = Rvperson::find()
        .find_also_related(TempPassword)
        .filter(
            Condition::all()
                .add(rvperson::Column::Name.eq(username))
                .add(
                    Condition::any()
                        .add(temppassword::Column::CreatedAt.gte(cutoff))
                        .add(temppassword::Column::Userid.is_null()),
                ),
        )
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find user by username {} from database",
                username
            ))
        })?;

    Ok(result.into())
}

pub async fn find_user_by_email(email: &str, db: &DatabaseConnection) -> Result<User> {
    let cutoff = Utc::now() - Duration::minutes(15);

    let result = Rvperson::find()
        .find_also_related(TempPassword)
        .filter(
            Condition::all()
                .add(rvperson::Column::Univident.eq(email))
                .add(
                    Condition::any()
                        .add(temppassword::Column::CreatedAt.gte(cutoff))
                        .add(temppassword::Column::Userid.is_null()),
                ),
        )
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find user by email {} from database",
                email
            ))
        })?;

    Ok(result.into())
}

pub async fn find_user_by_fullname(fullname: &str, db: &DatabaseConnection) -> Result<User> {
    let cutoff = Utc::now() - Duration::minutes(15);

    let result = Rvperson::find()
        .find_also_related(TempPassword)
        .filter(
            Condition::all()
                .add(rvperson::Column::Realname.eq(fullname))
                .add(
                    Condition::any()
                        .add(temppassword::Column::CreatedAt.gte(cutoff))
                        .add(temppassword::Column::Userid.is_null()),
                ),
        )
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find user by fullname {} from database",
                fullname
            ))
        })?;

    Ok(result.into())
}

pub async fn insert_user(user: InsertUserData, db: &DatabaseConnection) -> Result<User> {
    let now = Utc::now();
    let hash = bcrypt::hash(user.password, 11)?;

    let insert_user = rvperson::ActiveModel {
        name: Set(user.username.clone()),
        pass: Set(hash.clone()),
        univident: Set(user.email.clone()),
        realname: Set(Some(user.full_name.clone())),
        roleid: Set(Role::User.into()),
        ..Default::default()
    };

    let result = Rvperson::insert(insert_user).exec(db).await?;

    let insert_log = personhist::ActiveModel {
        time: Set(now.into()),
        actionid: Set(Actions::UserCreated.into()),
        userid1: Set(result.last_insert_id),
        userid2: Set(result.last_insert_id),
        ..Default::default()
    };

    let _ = Personhist::insert(insert_log).exec(db).await?;

    Ok(User {
        id: result.last_insert_id,
        username: user.username,
        full_name: user.full_name,
        email: user.email,
        role: Role::User,
        saldo: 0,
        privacy_level: PrivacyLevel::NoLimits,
        password_hash: hash,
        temp_password_hash: None,
        rfid_hash: None,
    })
}

fn old_rfid_hash(rfid_hex: &str) -> Result<String> {
    let rfid_bytes = hex::decode(rfid_hex)?;
    let salt_bytes = "rv-vakio-suola".as_bytes();
    let mut hasher = Sha256::new();
    hasher.update(salt_bytes);
    hasher.update(rfid_bytes);
    let digest = hasher.finalize();
    let hex_str = hex::encode(digest);

    let filtered = hex_str
        .chars()
        .enumerate()
        .filter(|(idx, c)| !(idx % 2 == 0 && *c == '0'))
        .map(|(_, c)| c)
        .collect();

    Ok(filtered)
}

fn new_rfid_hash(rfid_hex: &str, config: &AppConfig) -> Result<String> {
    let hash = bcrypt::hash_with_salt(rfid_hex, 11, config.rfid_salt)?;
    Ok(hash.format_for_version(bcrypt::Version::TwoB))
}

async fn migrate_rfid_hash(
    rfid: &str,
    config: &AppConfig,
    db: &DatabaseConnection,
) -> Result<Option<User>> {
    let rfid_hash = old_rfid_hash(rfid)?;

    let result = Rvperson::find()
        .filter(rvperson::Column::Rfid.eq(rfid_hash))
        .one(db)
        .await?;

    match result {
        Some(result) => {
            let user = update_user(
                result.userid,
                UpdateUserData {
                    username: None,
                    full_name: None,
                    email: None,
                    role: None,
                    saldo: None,
                    privacy_level: None,
                    password: None,
                    rfid: Some(rfid.to_string()),
                },
                config,
                db,
            )
            .await?;

            tracing::info!("Migrated user: {} rfid has to use bcrypt", user.username);
            Ok(Some(user))
        }
        None => Ok(None),
    }
}

pub async fn create_temp_password(user_id: i32, db: &DatabaseConnection) -> Result<String> {
    let now = Utc::now();

    let bytes: [u8; 5] = rand::rng().random();
    let temp_password = hex::encode(bytes);
    let hash = bcrypt::hash(&temp_password, 12)?;

    let insert_temp_password = temppassword::ActiveModel {
        userid: Set(user_id),
        temp_password: Set(hash),
        created_at: Set(now.into()),
    };

    let _ = TempPassword::insert(insert_temp_password).exec(db).await?;

    Ok(temp_password)
}

pub async fn find_by_rfid(
    rfid: &str,
    config: &AppConfig,
    db: &DatabaseConnection,
) -> Result<Option<User>> {
    let rfid_hash = new_rfid_hash(rfid, config)?;

    let user = Rvperson::find()
        .find_also_related(TempPassword)
        .filter(rvperson::Column::Rfid.eq(rfid_hash))
        .one(db)
        .await?;

    match user {
        Some(user) => return Ok(Some(user.into())),
        None => migrate_rfid_hash(rfid, config, db).await,
    }
}

pub async fn remove_temp_password(user_id: i32, db: &DatabaseConnection) -> Result<()> {
    let _ = TempPassword::delete_by_id(user_id).exec(db).await?;
    Ok(())
}

pub async fn update_user(
    user_id: i32,
    data: UpdateUserData,
    config: &AppConfig,
    db: &DatabaseConnection,
) -> Result<User> {
    let user = Rvperson::find_by_id(user_id).one(db).await?;

    let mut user: rvperson::ActiveModel = match user {
        Some(u) => u.into(),
        None => {
            tracing::error!("Cannot find user by id {user_id} from database");
            return Err(AppError::NotFound("User does not exist".to_string()));
        }
    };

    if let Some(username) = data.username {
        user.name = Set(username)
    }

    if let Some(full_name) = data.full_name {
        user.realname = Set(Some(full_name))
    }

    if let Some(email) = data.email {
        user.univident = Set(email)
    }

    if let Some(role) = data.role {
        user.roleid = Set(role.into())
    }

    if let Some(saldo) = data.saldo {
        user.saldo = Set(saldo)
    }

    if let Some(privacy_level) = data.privacy_level {
        user.privacy_level = Set(privacy_level.into())
    }

    if let Some(password) = data.password {
        let hash = bcrypt::hash(password, 11)?;
        user.pass = Set(hash)
    }

    if let Some(rfid) = data.rfid {
        let hash = new_rfid_hash(&rfid, config)?;
        user.rfid = Set(Some(hash));
    }

    let user = user.update(db).await?;

    Ok(user.into())
}

pub async fn leaderboard(db: &DatabaseConnection) -> Result<Vec<Leaderboard>> {
    let rows: Vec<Leaderboard> = Rvperson::find()
        .select_only()
        .column_as(rvperson::Column::Name, "username")
        .column(rvperson::Column::Saldo)
        .filter(rvperson::Column::PrivacyLevel.eq(i32::from(PrivacyLevel::NoLimits)))
        .order_by_desc(rvperson::Column::Saldo)
        .limit(50)
        .into_model::<Leaderboard>()
        .all(db)
        .await?;

    Ok(rows)
}

pub async fn deposit(
    user_id: i32,
    amount: i32,
    deposit_type: &str,
    db: &DatabaseConnection,
) -> Result<Deposit> {
    let txn = db.begin().await?;
    let now = Utc::now();

    let user = Rvperson::find()
        .filter(rvperson::Column::Userid.eq(user_id))
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow!(format!("User not found in depositing money",)))
        })?;

    let new_saldo = user.saldo + amount;

    let mut active_user: rvperson::ActiveModel = user.into();
    active_user.saldo = Set(new_saldo);
    let updated_user = active_user.update(&txn).await?;

    let saldo_history = saldohistory::ActiveModel {
        userid: Set(user_id),
        time: Set(now.into()),
        saldo: Set(Some(updated_user.saldo)),
        difference: Set(amount),
        ..Default::default()
    };

    let inserted_saldo_history = saldo_history.insert(&txn).await?;

    let action_id = match deposit_type {
        "banktransfer" => Actions::DepositedMoneyBankTransfer,
        "cash" => Actions::DepositedMoneyCash,
        _ => {
            return Err(AppError::Internal(anyhow!(format!(
                "Unknown deposit type: {:?}",
                deposit_type
            ))));
        }
    };

    let person_history = personhist::ActiveModel {
        time: Set(now.into()),
        actionid: Set(action_id.into()),
        userid1: Set(user_id),
        userid2: Set(user_id),
        saldhistid: Set(Some(inserted_saldo_history.saldhistid)),
        ..Default::default()
    };
    let inserted_user_history = person_history.insert(&txn).await?;

    txn.commit().await?;

    Ok(Deposit {
        deposit_id: inserted_user_history.pershistid,
        time: now,
        amount,
        balance_after: updated_user.saldo,
    })
}
