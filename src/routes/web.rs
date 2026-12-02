use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    account, admin, auth, categories, comments, contests, groups, home, mails, pages, problems, submissions, users,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/home", auth::home_page);
    route.get("/help", home::help);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::login_form);
        route.post("/login", auth::login);
        route.get("/register", auth::register_form);
        route.post("/register", auth::register);
        route.get("/password/forgot", auth::forgot_form);
        route.post("/password/forgot", auth::forgot_lookup);
        route.post("/password/reset", auth::reset_password);
    });

    route.post("/logout", auth::logout);

    route.get("/problems", problems::index);
    route.get("/problems/random", problems::random);
    route.get("/problems/import", problems::import_form);
    route.post("/problems/import", problems::import_xml);
    route.get("/problems/create", problems::create);
    route.post("/problems", problems::store);
    route.get("/problems/{problem}/export.xml", problems::export_xml);
    route.get("/problems/{problem}/edit", problems::edit);
    route.post("/problems/{problem}", problems::update);
    route.post("/problems/{problem}/toggle", problems::toggle);
    route.get("/problems/{problem}/testdata", problems::testdata);
    route.post("/problems/{problem}/testdata", problems::upload_testdata);
    route.post("/problems/{problem}/testdata/delete", problems::destroy_testdata);
    route.get("/problems/{problem}/testdata/download", problems::download_testdata);
    route.get("/problems/{problem}", problems::show);
    route.post("/problems/{problem}/comments", problems::comment);
    route.post("/problems/{problem}/tags", problems::add_tag);
    route.post("/problems/{problem}/submissions", submissions::store);

    route.get("/comments", comments::index);

    route.get("/submissions", submissions::index);
    route.post("/submissions/{submission}/rejudge", submissions::rejudge);
    route.get("/submissions/{submission}", submissions::show);

    route.get("/contests", contests::index);
    route.get("/contests/recent", contests::recent);
    route.get("/contests/series/create", contests::create_series);
    route.post("/contests/series", contests::store_series);
    route.get("/contests/series/{series}/edit", contests::edit_series);
    route.post("/contests/series/{series}", contests::update_series);
    route.get("/contests/rounds/create", contests::create_round);
    route.post("/contests/rounds", contests::store_round);
    route.get("/contests/{contest_round}/edit", contests::edit_round);
    route.post("/contests/{contest_round}", contests::update_round);
    route.get("/contests/{contest_round}/export", contests::export);
    route.get("/contests/{contest_round}", contests::show);

    route.get("/pages", pages::index);
    route.get("/pages/create", pages::create);
    route.post("/pages", pages::store);
    route.get("/pages/{page}/edit", pages::edit);
    route.post("/pages/{page}", pages::update);
    route.post("/pages/{page}/comments", pages::comment);
    route.get("/pages/{page}", pages::show);

    route.get("/users", users::index);
    route.get("/settings", users::panel);
    route.post("/settings", users::update_panel);
    route.post("/settings/password", account::update_password);
    route.post("/settings/security", account::update_security);
    route.get("/users/{user}", users::show);
    route.get("/admin/users/{user}/edit", users::admin_edit);
    route.post("/admin/users/{user}", users::admin_update);
    route.post("/admin/users/{user}/delete", users::admin_destroy);

    route.get("/mail", mails::index);
    route.post("/mail", mails::store);
    route.get("/mail/{mail}", mails::show);

    route.get("/admin", admin::index);
    route.get("/admin/settings", admin::settings);
    route.post("/admin/settings/{setting}", admin::update_setting);
    route.get("/admin/privileges", admin::privileges);
    route.post("/admin/privileges", admin::store_privilege);
    route.post("/admin/privileges/{privilege}/delete", admin::destroy_privilege);
    route.get("/admin/graders", admin::graders);
    route.post("/admin/graders", admin::store_grader);
    route.post("/admin/graders/{grader}/start", admin::start_grader);
    route.post("/admin/graders/{grader}/stop", admin::stop_grader);
    route.post("/admin/graders/{grader}/delete", admin::destroy_grader);
    route.get("/admin/login-logs", users::login_logs);
    route.get("/admin/groups", groups::index);
    route.post("/admin/groups", groups::store);
    route.post("/admin/groups/assign", groups::assign);
    route.post("/admin/groups/{group}", groups::update);
    route.get("/admin/categories", categories::index);
    route.post("/admin/categories", categories::store);
    route.post("/admin/categories/{category}", categories::update);
    route.post("/admin/categories/{category}/delete", categories::destroy);
    route.get("/admin/clear-records", admin::clear_form);
    route.post("/admin/clear-records", admin::clear_store);
    route.post("/admin/rank/recalculate", admin::recalculate_ranks);
    route.get("/admin/backup", admin::backup);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
