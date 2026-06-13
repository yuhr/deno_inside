use crate::extension::Extensions;
use crate::loader::Loader;
use deno_core::Extension;
use deno_core::ModuleSpecifier;
use deno_core::OpState;
use deno_resolver::npm::DenoInNpmPackageChecker;
use deno_resolver::npm::NpmResolver;
use deno_runtime::BootstrapOptions;
use deno_runtime::deno_fs::RealFs;
use deno_runtime::deno_permissions::Permissions;
use deno_runtime::deno_permissions::PermissionsContainer;
use deno_runtime::deno_web::BlobStore;
use deno_runtime::ops::worker_host::CreateWebWorkerCb;
use deno_runtime::permissions::RuntimePermissionDescriptorParser;
use deno_runtime::web_worker::WebWorker;
use deno_runtime::web_worker::WebWorkerOptions;
use deno_runtime::web_worker::WebWorkerServiceOptions;
use deno_runtime::web_worker::WorkerId;
use deno_runtime::worker::MainWorker;
use deno_runtime::worker::WorkerOptions;
use deno_runtime::worker::WorkerServiceOptions;
use futures::FutureExt;
use std::cell::RefCell;
use std::default::Default;
use std::ops::Deref;
use std::ops::DerefMut;
use std::rc::Rc;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

pub struct Workers {
	specifier: ModuleSpecifier,
	worker: MainWorker,
	state: Rc<RefCell<OpState>>,
	shutdown: CancellationToken,
}

impl Deref for Workers {
	type Target = MainWorker;
	fn deref(&self) -> &Self::Target {
		&self.worker
	}
}

impl DerefMut for Workers {
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.worker
	}
}

impl Workers {
	pub async fn bootstrap(
		specifier: ModuleSpecifier,
		permissions: Permissions,
		extensions: Vec<Arc<dyn 'static + Fn() -> Extension>>,
	) -> anyhow::Result<Self> {
		let loader = Rc::new(Loader::new(&specifier));
		let fs = Arc::new(RealFs);
		let blob_store = Arc::new(BlobStore::default());
		let extensions = Extensions(extensions);
		let worker = MainWorker::bootstrap_from_options(
			&specifier,
			WorkerServiceOptions::<
				DenoInNpmPackageChecker,
				NpmResolver<sys_traits::impls::RealSys>,
				sys_traits::impls::RealSys,
			> {
				deno_rt_native_addon_loader: None,
				module_loader: loader,
				permissions: PermissionsContainer::new(
					Arc::new(RuntimePermissionDescriptorParser::new(sys_traits::impls::RealSys)),
					permissions,
				),
				blob_store: blob_store.clone(),
				broadcast_channel: Default::default(),
				feature_checker: Default::default(),
				node_services: Default::default(),
				npm_process_state_provider: Default::default(),
				root_cert_store_provider: Default::default(),
				fetch_dns_resolver: Default::default(),
				shared_array_buffer_store: Default::default(),
				compiled_wasm_module_store: Default::default(),
				v8_code_cache: Default::default(),
				fs,
				bundle_provider: None,
			},
			create_worker_options(specifier.clone(), blob_store, extensions),
		);

		let state = worker.js_runtime.op_state();
		let shutdown = CancellationToken::new();

		Ok(Workers { specifier, worker, state, shutdown })
	}

	pub async fn run(self) -> anyhow::Result<i32> {
		async fn execute(
			mut worker: MainWorker,
			specifier: ModuleSpecifier,
		) -> anyhow::Result<i32> {
			worker.execute_main_module(&specifier).await?;
			worker.dispatch_load_event()?;
			loop {
				worker.run_event_loop(false).await?;
				if !worker.dispatch_beforeunload_event()? {
					if !worker.dispatch_process_beforeexit_event()? {
						break;
					}
				}
			}
			worker.dispatch_unload_event()?;
			worker.dispatch_process_exit_event()?;
			worker.run_event_loop(false).await?;
			Ok(worker.exit_code())
		}

		let Self { worker, specifier, state, shutdown } = self;
		let mut event_loop = execute(worker, specifier).boxed_local();
		let mut exit_code = 0;
		tokio::select! {
			biased;
			_ = shutdown.cancelled() => {},
			result = &mut event_loop => {
				exit_code = result?;
			},
		}
		Ok(exit_code)
	}
}

fn create_worker_options(
	specifier: ModuleSpecifier,
	blob_store: Arc<BlobStore>,
	extensions: Extensions,
) -> WorkerOptions {
	fn create_web_worker_callback(
		specifier: ModuleSpecifier,
		blob_store: Arc<BlobStore>,
		extensions: Extensions,
	) -> Arc<CreateWebWorkerCb> {
		Arc::new(move |args| {
			let loader = Rc::new(Loader::new(specifier.clone()));
			let default =
				create_worker_options(specifier.clone(), blob_store.clone(), extensions.clone());
			let permission_desc_parser =
				Arc::new(RuntimePermissionDescriptorParser::new(sys_traits::impls::RealSys));
			let fs = Arc::new(RealFs);
			let worker_id = WorkerId::new();

			let (worker, sendable_handle) = WebWorker::bootstrap_from_options(
				WebWorkerServiceOptions::<
					DenoInNpmPackageChecker,
					NpmResolver<sys_traits::impls::RealSys>,
					sys_traits::impls::RealSys,
				> {
					module_loader: loader,
					permissions: PermissionsContainer::allow_all(permission_desc_parser),
					blob_store: blob_store.clone(),
					broadcast_channel: Default::default(),
					feature_checker: Default::default(),
					node_services: Default::default(),
					npm_process_state_provider: Default::default(),
					root_cert_store_provider: Default::default(),
					shared_array_buffer_store: Default::default(),
					compiled_wasm_module_store: Default::default(),
					fs,
					bundle_provider: Default::default(),
					deno_rt_native_addon_loader: Default::default(),
					main_inspector_session_tx: Default::default(),
				},
				WebWorkerOptions {
					name: worker_id.to_string(),
					main_module: specifier.clone(),
					worker_id: worker_id.clone(),
					bootstrap: default.bootstrap,
					extensions: default.extensions,
					create_params: default.create_params,
					startup_snapshot: default.startup_snapshot,
					unsafely_ignore_certificate_errors: default.unsafely_ignore_certificate_errors,
					seed: default.seed,
					create_web_worker_cb: default.create_web_worker_cb,
					format_js_error_fn: default.format_js_error_fn,
					worker_type: args.worker_type,
					stdio: default.stdio,
					cache_storage_dir: default.cache_storage_dir,
					close_on_idle: args.close_on_idle,
					maybe_worker_metadata: args.maybe_worker_metadata,
					enable_stack_trace_arg_in_ops: default.enable_stack_trace_arg_in_ops,
					enable_raw_imports: true,
					maybe_coverage_dir: None,
					maybe_cpu_prof_config: None,
					residual_lazy_esm_sources: Default::default(),
					residual_lazy_js_sources: Default::default(),
					trace_ops: default.trace_ops,
				},
			);
			(worker, sendable_handle)
		})
	}

	WorkerOptions {
		extensions: extensions.clone().0.into_iter().map(|f| f()).collect(),
		create_web_worker_cb: create_web_worker_callback(specifier.clone(), blob_store, extensions),
		startup_snapshot: None,
		bootstrap: BootstrapOptions { location: Some(specifier), ..Default::default() },
		..Default::default()
	}
}