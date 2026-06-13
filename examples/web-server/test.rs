use deno_inside::ModuleSpecifier;
use deno_inside::deno_permissions::Permissions;
use deno_inside::workers::Workers;
use std::path::Path;

async fn basic() {
	let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("main.ts");
	let specifier = ModuleSpecifier::from_file_path(path).unwrap();
	let workers = Workers::bootstrap(specifier, Permissions::allow_all(), vec![]).await.unwrap();
	let exit_code = workers.run().await.unwrap();
	assert_eq!(exit_code, 0);
}

#[tokio::test]
async fn test() {
	basic().await;
}