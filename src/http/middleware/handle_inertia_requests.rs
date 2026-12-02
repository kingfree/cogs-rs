use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Category, ContestRound, Mail, Privilege, User};
use crate::support;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let unread = if let Some(user) = &user {
            Mail::query()
                .filter(Mail::to_id.eq(user.id) & Mail::read.eq(false))
                .count()
                .await
                .unwrap_or(0)
        } else {
            0
        };
        let unread_sent = if let Some(user) = &user {
            Mail::query()
                .filter(Mail::from_id.eq(user.id) & Mail::read.eq(false))
                .count()
                .await
                .unwrap_or(0)
        } else {
            0
        };

        let privileges = if let Some(user) = &user {
            Privilege::query()
                .filter(Privilege::user_id.eq(user.id) & Privilege::enabled.eq(true))
                .get()
                .await?
                .into_iter()
                .map(|row| row.privilege)
                .collect::<Vec<i32>>()
        } else {
            Vec::new()
        };

        let now = support::unix_now();
        let live = ContestRound::query()
            .filter(ContestRound::start_time.le(now as i32) & ContestRound::end_time.gt(now as i32))
            .count()
            .await?;
        let upcoming = ContestRound::query()
            .filter(ContestRound::start_time.gt(now as i32))
            .count()
            .await?;

        let settings = support::settings_map().await?;
        let site_name = settings
            .get("global_sitename")
            .cloned()
            .unwrap_or_else(|| "COGS".into());
        let can_manage = user
            .as_ref()
            .is_some_and(|current| support::can_manage(current.is_admin, &privileges));
        let categories = Category::query().order_by(Category::name.asc()).limit(80).get().await?;
        let tail = settings.get("global_tail").cloned();
        let site_head = settings.get("global_head").cloned();
        let wallpaper = user.as_ref().and_then(|current| current.wallpaper.clone());
        let user_style = user
            .as_ref()
            .and_then(|current| current.user_style.clone())
            .unwrap_or_else(|| "teal".into());
        let navbar_dark = user.as_ref().is_some_and(|current| current.navbar_dark);

        Ok(props! {
            name => site_name,
            auth => user,
            unreadMail => unread,
            unreadSent => unread_sent,
            privileges => privileges,
            canManage => can_manage,
            contestLive => live,
            contestUpcoming => upcoming,
            categories => categories,
            tail => tail,
            siteHead => site_head,
            wallpaper => wallpaper,
            userStyle => user_style,
            navbarDark => navbar_dark,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
