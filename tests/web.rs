use laravel::testing::prelude::*;

#[laravel::test]
async fn the_studio_renders(app: Application) {
    app.get("/").await.assert_ok();
    app.get("/?species=palm&seed=12&palette=tropical").await.assert_ok();
    app.get("/atlas").await.assert_ok();
    app.get("/api-docs").await.assert_ok();
}

#[laravel::test]
async fn images_come_back_with_the_right_type_and_cache_header(app: Application) {
    let png = app.get("/api/tree.png?species=pine&seed=5").await;
    png.assert_ok();
    png.assert_header("content-type", "image/png");
    png.assert_header("cache-control", "public, max-age=86400, stale-while-revalidate=604800");
    app.get("/api/tree.svg?species=cactus")
        .await
        .assert_header("content-type", "image/svg+xml");
    app.get("/api/forest.png?w=120&h=60&scale=2").await.assert_ok();
}

#[laravel::test]
async fn bad_input_falls_back_instead_of_failing(app: Application) {
    app.get("/api/tree.png?species=banana&size=7&scale=999&palette=nope&seed=abc")
        .await
        .assert_ok();
    app.get("/api/sheet.png?species=all&rows=999").await.assert_ok();
}
