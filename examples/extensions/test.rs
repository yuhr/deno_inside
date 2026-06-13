use deno_inside::ModuleSpecifier;
use deno_inside::deno_permissions::Permissions;
use deno_inside::workers::Workers;
use std::path::Path;
use std::sync::Arc;

// See <https://docs.rs/deno_core/latest/deno_core/attr.op2.html> for more usage.
#[deno_inside::op2]
#[string]
fn op_hello() -> String {
	"Hello from Rust!".to_string()
}

deno_inside::extension!(
	ext_hello,
	ops = [op_hello],
	esm_entry_point = "ext:ext_hello/hello.ts",
	esm = ["hello.ts"]
);

async fn basic() {
	let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("main.ts");
	let specifier = ModuleSpecifier::from_file_path(path).unwrap();
	let workers =
		Workers::bootstrap(specifier, Permissions::allow_all(), vec![Arc::new(ext_hello::init)])
			.await
			.unwrap();
	let exit_code = workers.run().await.unwrap();
	assert_eq!(exit_code, 0);
}

#[tokio::test]
async fn test() {
	basic().await;
}