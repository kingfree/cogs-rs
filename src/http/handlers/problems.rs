use laravel::auth::{Auth, Authenticated};
use laravel::http::File;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use tokio::fs;

use crate::models::{Category, Comment, Problem, ProblemTag, Submission, User};
use crate::policies::ProblemPolicy;
use crate::support;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ProblemFilters {
    pub key: Option<String>,
    pub caid: Option<i64>,
    pub diff: Option<i32>,
    pub rank: Option<String>,
    pub order: Option<String>,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<ProblemFilters>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let user = auth.user().await?;
    let mut query = Problem::query();

    if let Some(caid) = filters.caid {
        let tagged = ProblemTag::query()
            .filter(ProblemTag::category_id.eq(caid))
            .get()
            .await?;
        let ids: Vec<i64> = tagged.into_iter().map(|tag| tag.problem_id).collect();
        query = query.filter(Problem::id.is_in(&ids));
    } else if let Some(current) = &user {
        if !current.is_admin {
            query = query.filter(Problem::read_force.le(current.read_force));
        }
    } else {
        query = query.filter(Problem::read_force.le(0));
    }

    if let Some(key) = filters.key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(pid) = key.parse::<i64>() {
            query = query.filter(Problem::id.eq(pid) | Problem::name.contains(key) | Problem::filename.contains(key));
        } else {
            query = query.filter(Problem::name.contains(key) | Problem::filename.contains(key));
        }
    }

    if let Some(diff) = filters.diff {
        query = query.filter(Problem::difficulty.eq(diff));
    }

    let desc = filters.order.as_deref() == Some("desc");
    query = match filters.rank.as_deref() {
        Some("name") if desc => query.order_by(Problem::name.desc()),
        Some("name") => query.order_by(Problem::name.asc()),
        Some("filename") if desc => query.order_by(Problem::filename.desc()),
        Some("filename") => query.order_by(Problem::filename.asc()),
        Some("timelimit") if desc => query.order_by(Problem::time_limit.desc()),
        Some("timelimit") => query.order_by(Problem::time_limit.asc()),
        Some("difficulty") if desc => query.order_by(Problem::difficulty.desc()),
        Some("difficulty") => query.order_by(Problem::difficulty.asc()),
        Some("acceptcnt") if desc => query.order_by(Problem::accept_count.desc()),
        Some("acceptcnt") => query.order_by(Problem::accept_count.asc()),
        Some("submitcnt") if desc => query.order_by(Problem::submit_count.desc()),
        Some("submitcnt") => query.order_by(Problem::submit_count.asc()),
        Some("plugin") if desc => query.order_by(Problem::plugin.desc()),
        Some("plugin") => query.order_by(Problem::plugin.asc()),
        Some("pid") if desc => query.order_by(Problem::id.desc()),
        Some("pid") => query.order_by(Problem::id.asc()),
        _ if desc => query.order_by(Problem::id.desc()),
        _ => query.order_by(Problem::id.asc()),
    };

    let problems = query.paginate(support::page_size(&settings)).await?;
    let categories = Category::query().order_by(Category::id.asc()).get().await?;
    let can_create = user.is_some();
    let can_edit = match &user {
        Some(current) => {
            support::can(current, support::PRI_EDIT_PROBLEM).await?
                || support::can(current, support::PRI_VIEW_PROBLEM).await?
        }
        None => false,
    };

    Ok(inertia::render(
        "problems/Index",
        props! {
            problems,
            categories,
            filters => filters,
            canCreate => can_create,
            canEdit => can_edit,
        },
    ))
}

pub async fn show(auth: Auth<User>, problem: Problem) -> laravel::Result<Page> {
    let user = auth.user().await?;
    if !ProblemPolicy::view(user.as_ref(), &problem) {
        laravel::abort!(403);
    }
    let mut can_edit_problem = user.as_ref().is_some_and(|current| current.is_admin);
    let mut can_view_data = can_edit_problem;
    if let Some(current) = &user {
        if problem.group_id > 0
            && current.id != problem.author_id
            && !support::can(current, support::PRI_VIEW_PROBLEM).await?
            && !support::group_allows(current, problem.group_id).await?
        {
            laravel::abort!(403);
        }
        can_edit_problem = can_edit_problem
            || current.id == problem.author_id
            || support::can(current, support::PRI_EDIT_PROBLEM).await?;
        can_view_data =
            can_view_data || current.id == problem.author_id || support::can(current, support::PRI_VIEW_DATA).await?;
    } else if problem.group_id > 0 {
        laravel::abort!(403);
    }

    let comments = Comment::query()
        .with(Comment::user)
        .filter(Comment::problem_id.eq(Some(problem.id)))
        .order_by(Comment::id.desc())
        .limit(50)
        .get()
        .await?;

    let tags = ProblemTag::query()
        .with(ProblemTag::category)
        .filter(ProblemTag::problem_id.eq(problem.id))
        .get()
        .await?;

    let ranks = Submission::query()
        .with(Submission::user)
        .filter(Submission::problem_id.eq(problem.id))
        .order_by(Submission::score.desc())
        .limit(12)
        .get()
        .await?;

    let mine = if let Some(current) = &user {
        Submission::query()
            .filter(Submission::problem_id.eq(problem.id) & Submission::user_id.eq(current.id))
            .order_by(Submission::score.desc())
            .first()
            .await?
    } else {
        None
    };
    let plugin_name = support::plugin_name(problem.plugin);
    let difficulty_name = support::difficulty_name(problem.difficulty);
    let can_tag = match &user {
        Some(current) => {
            current.id == problem.author_id
                || support::can(current, support::PRI_EDIT_PROBLEM).await?
                || Submission::query()
                    .filter(
                        Submission::user_id.eq(Some(current.id))
                            & Submission::problem_id.eq(problem.id)
                            & Submission::accepted.eq(1),
                    )
                    .exists()
                    .await?
        }
        None => false,
    };

    Ok(inertia::render(
        "problems/Show",
        props! {
            problem,
            comments,
            tags,
            ranks,
            mine,
            pluginName => plugin_name,
            difficultyName => difficulty_name,
            canSubmit => user.as_ref().is_some_and(|current| ProblemPolicy::submit(current, &problem)),
            canEdit => can_edit_problem,
            canData => can_view_data,
            canTag => can_tag,
        },
    ))
}

pub async fn create(Authenticated(_user): Authenticated<User>) -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name.asc()).get().await?;
    Ok(inertia::render(
        "problems/Edit",
        props! {
            problem => None::<Problem>,
            categories,
            selected => Vec::<i64>::new(),
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, problem: Problem) -> laravel::Result<Page> {
    if user.id != problem.author_id && !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    let categories = Category::query().order_by(Category::name.asc()).get().await?;
    let selected = ProblemTag::query()
        .filter(ProblemTag::problem_id.eq(problem.id))
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.category_id)
        .collect::<Vec<i64>>();
    Ok(inertia::render(
        "problems/Edit",
        props! { problem => Some(problem), categories, selected },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProblemForm {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(64))]
    filename: String,
    detail: Option<String>,
    #[serde(default)]
    time_limit: i32,
    memory_limit: Option<i32>,
    #[serde(default)]
    difficulty: i32,
    #[serde(default)]
    plugin: i32,
    #[serde(default)]
    read_force: i32,
    #[serde(default)]
    submittable: bool,
    #[serde(default)]
    group_id: i32,
    #[serde(default)]
    data_count: i32,
    categories: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ProblemForm>,
) -> laravel::Result<Redirect> {
    if Problem::query()
        .filter(Problem::filename.eq(&form.filename))
        .exists()
        .await?
    {
        laravel::validation::invalid!(filename => "文件名必须唯一。");
    }
    if Problem::query().filter(Problem::name.eq(&form.name)).exists().await? {
        laravel::validation::invalid!(name => "题目标题必须唯一。");
    }

    let submittable = user.is_admin && form.submittable;
    let problem = laravel::model::create!(Problem {
        name: &form.name,
        filename: &form.filename,
        detail: form.detail.as_deref(),
        time_limit: form.time_limit.max(1),
        memory_limit: form.memory_limit,
        difficulty: form.difficulty,
        plugin: form.plugin,
        read_force: form.read_force,
        submittable,
        group_id: form.group_id,
        data_count: form.data_count,
        author_id: user.id,
        added_at: support::unix_now() as i32,
    })
    .await?;
    sync_categories(problem.id, form.categories.as_deref()).await?;

    fs::create_dir_all(format!("storage/app/problems/{}", problem.filename)).await?;
    inertia::flash("toast", "题目已保存。待审核后才会开放提交。")?;
    Ok(Redirect::to(format!("/problems/{}", problem.id)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut problem: Problem,
    Valid(form): Valid<ProblemForm>,
) -> laravel::Result<Redirect> {
    if user.id != problem.author_id && !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    if Problem::query()
        .filter(Problem::filename.eq(&form.filename) & Problem::id.ne(problem.id))
        .exists()
        .await?
    {
        laravel::validation::invalid!(filename => "文件名必须唯一。");
    }

    let submittable = if user.is_admin {
        form.submittable
    } else {
        problem.submittable
    };

    laravel::model::update!(problem {
        name: &form.name,
        filename: &form.filename,
        detail: form.detail.as_deref(),
        time_limit: form.time_limit.max(1),
        memory_limit: form.memory_limit,
        difficulty: form.difficulty,
        plugin: form.plugin,
        read_force: form.read_force,
        submittable,
        group_id: form.group_id,
        data_count: form.data_count,
    })
    .await?;
    sync_categories(problem.id, form.categories.as_deref()).await?;

    fs::create_dir_all(format!("storage/app/problems/{}", form.filename)).await?;
    Ok(Redirect::to(format!("/problems/{}", problem.id)))
}

pub async fn toggle(Authenticated(user): Authenticated<User>, mut problem: Problem) -> laravel::Result<Redirect> {
    if !(support::can(&user, support::PRI_EDIT_PROBLEM).await?
        && support::can(&user, support::PRI_VIEW_PROBLEM).await?)
    {
        laravel::abort!(403);
    }
    laravel::model::update!(problem {
        submittable: !problem.submittable
    })
    .await?;
    Ok(Redirect::to("/problems"))
}

pub async fn random(auth: Auth<User>) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    let problems = Problem::query()
        .filter(Problem::submittable.eq(true))
        .order_by(Problem::id.asc())
        .get()
        .await?;
    if problems.is_empty() {
        return Ok(Redirect::to("/problems"));
    }

    let mut candidates = Vec::new();
    if let Some(current) = &user {
        for problem in &problems {
            let solved = Submission::query()
                .filter(
                    Submission::user_id.eq(current.id)
                        & Submission::problem_id.eq(problem.id)
                        & Submission::accepted.eq(1),
                )
                .exists()
                .await?;
            if !solved {
                candidates.push(problem.id);
            }
        }
    }
    if candidates.is_empty() {
        candidates = problems.iter().map(|problem| problem.id).collect();
    }
    let index = (support::unix_now() as usize).saturating_mul(2654435761) % candidates.len();
    Ok(Redirect::to(format!("/problems/{}", candidates[index])))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewComment {
    #[validate(required)]
    detail: String,
    #[serde(default)]
    show_code: bool,
}

pub async fn comment(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    Valid(form): Valid<NewComment>,
) -> laravel::Result<Redirect> {
    laravel::model::create!(Comment {
        problem_id: Some(problem.id),
        user_id: Some(user.id),
        detail: &form.detail,
        posted_at: support::unix_now() as i32,
        show_code: form.show_code,
    })
    .await?;

    Ok(Redirect::to(format!("/problems/{}", problem.id)))
}

pub async fn testdata(Authenticated(user): Authenticated<User>, problem: Problem) -> laravel::Result<Page> {
    if !(user.id == problem.author_id || support::can(&user, support::PRI_VIEW_DATA).await?) {
        laravel::abort!(403);
    }
    let dir = format!("storage/app/problems/{}", problem.filename);
    let mut files = Vec::new();
    if fs::metadata(&dir).await.is_ok() {
        let mut entries = fs::read_dir(&dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name().to_string_lossy().into_owned();
            if support::safe_testdata_name(&name).is_some() {
                files.push(name);
            }
        }
        files.sort();
    }

    Ok(inertia::render("problems/Testdata", props! { problem, files }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TestdataUpload {
    #[validate(required)]
    file: laravel::http::UploadedFile,
}

pub async fn upload_testdata(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    Valid(form): Valid<TestdataUpload>,
) -> laravel::Result<Redirect> {
    if !(user.id == problem.author_id || support::can(&user, support::PRI_VIEW_DATA).await?) {
        laravel::abort!(403);
    }
    let Some(name) = support::safe_testdata_name(form.file.client_name()) else {
        laravel::validation::invalid!(file => "只允许 .in / .out / .ans 文件名。");
    };
    let dir = format!("storage/app/problems/{}", problem.filename);
    fs::create_dir_all(&dir).await?;
    let bytes = form.file.bytes().await?;
    fs::write(format!("{dir}/{name}"), bytes).await?;
    Ok(Redirect::to(format!("/problems/{}/testdata", problem.id)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteTestdata {
    #[validate(required)]
    name: String,
}

pub async fn destroy_testdata(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    Valid(form): Valid<DeleteTestdata>,
) -> laravel::Result<Redirect> {
    if !(user.id == problem.author_id || support::can(&user, support::PRI_VIEW_DATA).await?) {
        laravel::abort!(403);
    }
    if let Some(name) = support::safe_testdata_name(&form.name) {
        let _ = fs::remove_file(format!("storage/app/problems/{}/{}", problem.filename, name)).await;
    }
    Ok(Redirect::to(format!("/problems/{}/testdata", problem.id)))
}

pub async fn download_testdata(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    Query(query): Query<DeleteTestdataQuery>,
) -> laravel::Result<File> {
    if user.id != problem.author_id && !support::can(&user, support::PRI_VIEW_DATA).await? {
        laravel::abort!(403);
    }
    let Some(name) = support::safe_testdata_name(&query.name) else {
        laravel::abort!(404);
    };
    Ok(File::download(format!(
        "storage/app/problems/{}/{}",
        problem.filename, name
    )))
}

#[laravel::query]
pub struct DeleteTestdataQuery {
    pub name: String,
}

pub async fn export_xml(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
) -> laravel::Result<laravel::http::Download> {
    if user.id != problem.author_id && !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<cogs>\n  <problem>\n    <name><![CDATA[{}]]></name>\n    <filename>{}</filename>\n    <timelimit>{}</timelimit>\n    <memorylimit>{}</memorylimit>\n    <difficulty>{}</difficulty>\n    <plugin>{}</plugin>\n    <readforce>{}</readforce>\n    <detail><![CDATA[{}]]></detail>\n  </problem>\n</cogs>\n",
        problem.name,
        support::xml_escape(&problem.filename),
        problem.time_limit,
        problem.memory_limit.unwrap_or(128),
        problem.difficulty,
        problem.plugin,
        problem.read_force,
        problem.detail.unwrap_or_default(),
    );
    Ok(laravel::http::Download::new(format!("p{}.xml", problem.id), xml))
}

pub async fn import_form(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    Ok(inertia::render("problems/Import", props! {}))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportXml {
    xml: Option<String>,
    file: Option<laravel::http::UploadedFile>,
}

pub async fn import_xml(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ImportXml>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    let mut xml = form.xml.unwrap_or_default();
    if xml.trim().is_empty()
        && let Some(file) = form.file
    {
        xml = String::from_utf8_lossy(&file.bytes().await?).into_owned();
    }
    if xml.trim().is_empty() {
        laravel::validation::invalid!(xml => "请粘贴或上传 XML。");
    }
    let items = support::xml_items(&xml);
    if items.is_empty() {
        laravel::validation::invalid!(xml => "未找到 <problem> 或 <item>。");
    }
    let mut last_id = 0i64;
    for item in items {
        let name = support::xml_tag(&item, "name")
            .or_else(|| support::xml_tag(&item, "title"))
            .unwrap_or_else(|| "imported".into());
        let filename = support::xml_tag(&item, "filename").unwrap_or_else(|| format!("p{}", support::unix_now()));
        let detail = support::xml_tag(&item, "detail").or_else(|| support::xml_tag(&item, "description"));
        let time_limit = support::xml_tag(&item, "timelimit")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(1000);
        let memory_limit = support::xml_tag(&item, "memorylimit").and_then(|v| v.parse::<i32>().ok());
        let difficulty = support::xml_tag(&item, "difficulty")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let plugin = support::xml_tag(&item, "plugin")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(1);
        let created = laravel::model::create!(Problem {
            name: name.as_str(),
            filename: filename.as_str(),
            detail: detail.as_deref(),
            time_limit,
            memory_limit,
            difficulty,
            plugin,
            author_id: user.id,
            submittable: false,
            added_at: support::unix_now() as i32,
        })
        .await?;
        last_id = created.id;
        fs::create_dir_all(format!("storage/app/problems/{filename}")).await?;
    }
    inertia::flash("toast", "XML 已导入（默认不可提交，待审核）。")?;
    Ok(Redirect::to(format!("/problems/{last_id}")))
}

/// Replace a problem's category tags with the submitted comma/space separated category ids.
async fn sync_categories(problem_id: i64, categories: Option<&str>) -> laravel::Result<()> {
    ProblemTag::query()
        .filter(ProblemTag::problem_id.eq(problem_id))
        .delete()
        .await?;
    for category_id in support::parse_ids(categories.unwrap_or_default()) {
        if Category::find(category_id).await?.is_some() {
            laravel::model::create!(ProblemTag {
                problem_id,
                category_id
            })
            .await?;
        }
    }
    Ok(())
}
#[laravel::input]
#[validate(authenticated)]
pub struct NewTag {
    #[validate(required, max_length(24))]
    name: String,
}

pub async fn add_tag(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    Valid(form): Valid<NewTag>,
) -> laravel::Result<Redirect> {
    let accepted = Submission::query()
        .filter(
            Submission::user_id.eq(Some(user.id)) & Submission::problem_id.eq(problem.id) & Submission::accepted.eq(1),
        )
        .exists()
        .await?;
    if !accepted && !support::can(&user, support::PRI_EDIT_PROBLEM).await? {
        laravel::abort!(403);
    }
    let name = form.name.trim();
    let category = match Category::query().filter(Category::name.eq(name)).first().await? {
        Some(category) => category,
        None => {
            laravel::model::create!(Category {
                name,
                memo: Some("由选手在题目页添加"),
            })
            .await?
        }
    };
    if !ProblemTag::query()
        .filter(ProblemTag::problem_id.eq(problem.id) & ProblemTag::category_id.eq(category.id))
        .exists()
        .await?
    {
        laravel::model::create!(ProblemTag {
            problem_id: problem.id,
            category_id: category.id,
        })
        .await?;
    }
    Ok(Redirect::to(format!("/problems/{}", problem.id)))
}
