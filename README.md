<br />
<div align="center">

# Deno Inside™︎

A hassle-free way to integrate Deno into your Rust application.

<div>
	<a ref="https://crates.io/crates/deno_inside"><img alt="crates.io" src="https://img.shields.io/crates/v/deno_inside"></a>
	<a ref="https://docs.rs/deno_inside/latest/deno_inside/"><img alt="docs.rs" src="https://img.shields.io/docsrs/deno_inside"></a>
	<a ref="https://github.com/yuhr/deno_inside/blob/develop/LICENSE"><img alt="License" src="https://img.shields.io/github/license/yuhr/deno_inside"></a>
</div>
</div>
<br /><br />

## Example

```rust
// test.rs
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
```

```typescript
// main.ts
console.log("Hello, from Deno Inside!")
console.log(await(await fetch("https://example.com")).text())
```