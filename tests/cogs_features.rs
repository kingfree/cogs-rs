use laravel::testing::prelude::*;

use app::models::language_name;
use app::support;

#[laravel::test]
fn original_language_ids_match_cogs() {
    assert_eq!(language_name(0), "Pascal");
    assert_eq!(language_name(1), "C");
    assert_eq!(language_name(2), "C++");
    assert_eq!(language_name(4), "Python");
}

#[laravel::test]
fn plugin_and_privilege_labels() {
    assert_eq!(support::plugin_name(1), "简单对比");
    assert_eq!(support::plugin_name(2), "逐字节对比");
    assert!(support::has_privilege(true, &[], support::PRI_SETTINGS));
    assert!(support::can_manage(false, &[11]));
}

#[laravel::test]
async fn home_and_problem_list_render(app: Application) {
    app.get("/").await.assert_ok();
    app.get("/problems").await.assert_ok();
    app.get("/submissions").await.assert_ok();
    app.get("/comments").await.assert_ok();
    app.get("/help").await.assert_ok();
}
