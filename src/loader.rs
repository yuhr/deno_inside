use deno_ast::EmitOptions;
use deno_ast::MediaType;
use deno_ast::ParseParams;
use deno_ast::TranspileModuleOptions;
use deno_ast::TranspileOptions;
use deno_ast::parse_module;
use deno_cache_dir::url_to_filename;
use deno_core::ModuleLoadResponse;
use deno_core::ModuleLoader;
use deno_core::ModuleResolutionError;
use deno_core::ModuleSource;
use deno_core::ModuleSourceCode;
use deno_core::ModuleSpecifier;
use deno_core::ModuleType;
use deno_core::ResolutionKind;
use deno_core::error::JsError;
use deno_core::error::ModuleLoaderError;
use deno_core::resolve_import;
use deno_error::JsErrorBox;
use deno_runtime::deno_fetch::create_http_client;
use http::Request;
use http_body_util::BodyExt;

#[derive(Debug)]
pub struct Loader {
	name: String,
}

impl Loader {
	pub fn new(name: impl AsRef<str>) -> Self {
		let name = name.as_ref().to_string();
		Self { name }
	}
}

impl ModuleLoader for Loader {
	fn resolve(
		&self,
		specifier: &str,
		referrer: &str,
		kind: ResolutionKind,
	) -> deno_core::ModuleResolveResponse {
		resolve_import(specifier, referrer).map_err(JsErrorBox::from_err)
	}

	fn load(
		&self,
		specifier: &ModuleSpecifier,
		maybe_referrer: Option<&deno_core::ModuleLoadReferrer>,
		options: deno_core::ModuleLoadOptions,
	) -> ModuleLoadResponse {
		let specifier = specifier.clone();
		let name = self.name.clone();
		ModuleLoadResponse::Async(Box::pin(async move {
			let content = match specifier.scheme() {
				"file" => {
					let path = specifier.to_file_path().unwrap();
					std::fs::read(path).map_err(JsErrorBox::from_err)?
				}
				_ => {
					let cache_path = dirs::cache_dir()
						.unwrap()
						.join(name.as_str())
						.join(url_to_filename(&specifier).map_err(JsErrorBox::from_err)?);
					if let Some(content) = std::fs::read(&cache_path).ok() {
						content
					} else {
						log::trace!("fetching module <{specifier}>");
						let client = create_http_client(name.as_str(), Default::default()).unwrap();
						let response = client
							.send(
								Request::get(specifier.to_string())
									.body(deno_runtime::deno_fetch::ReqBody::empty())
									.unwrap(),
							)
							.await
							.unwrap();
						let content = response.into_body().collect().await?.to_bytes().to_vec();
						let parent = cache_path.parent().unwrap();
						std::fs::create_dir_all(parent).unwrap();
						std::fs::write(&cache_path, &content).map_err(JsErrorBox::from_err);
						content
					}
				}
			};
			let content = String::from_utf8(content).unwrap();
			let content = parse_module(ParseParams {
				specifier: specifier.clone(),
				media_type: MediaType::TypeScript,
				capture_tokens: true,
				maybe_syntax: None,
				scope_analysis: false,
				text: content.into(),
			})
			.unwrap()
			.transpile(
				&TranspileOptions { ..Default::default() },
				&TranspileModuleOptions { ..Default::default() },
				&EmitOptions { ..Default::default() },
			)
			.unwrap()
			.into_source()
			.text;
			Ok(ModuleSource::new(
				ModuleType::JavaScript,
				ModuleSourceCode::String(content.into()),
				&specifier,
				None,
			))
		}))
	}
}

struct Reader;